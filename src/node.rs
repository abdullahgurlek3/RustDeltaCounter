use crate::codec::{decode_key_delta, decode_peers, encode_key_delta, encode_peers};
use crate::dlog;
use crate::driver::TransportDriver;
use crate::gcounter::NodeId;
use crate::local::LocalMultiCounter;
use crate::multikey::MultiKeyCounter;
use crate::snapshot::{load_snapshot, save_snapshot};
use rand::seq::SliceRandom;
use std::collections::HashSet;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Notify, RwLock};

pub struct CounterNode<D: TransportDriver> {
    local: LocalMultiCounter,
    crdt: Mutex<MultiKeyCounter>,
    driver: Arc<D>,
    peers: RwLock<HashSet<SocketAddr>>,
    notify: Notify,
}

impl<D: TransportDriver + 'static> CounterNode<D> {
    pub fn start(id: NodeId, driver: D, peers: Vec<SocketAddr>, tick: Duration) -> Arc<Self> {
        Self::start_with_snapshot(id, driver, peers, tick, None)
    }

    pub fn start_with_snapshot(
        id: NodeId, driver: D, peers: Vec<SocketAddr>, tick: Duration, snapshot: Option<PathBuf>,
    ) -> Arc<Self> {
        dlog!("[node {id}] starting (tick={tick:?}, peers={peers:?}, snapshot={snapshot:?})");
        let mut mk = MultiKeyCounter::new(id);
        if let Some(ref p) = snapshot {
            if let Some(s) = load_snapshot(p) {
                mk.merge(&s);
                dlog!("[node {id}] loaded snapshot total={}", mk.total_value());
            }
        }
        let node = Arc::new(Self {
            local: LocalMultiCounter::new(),
            crdt: Mutex::new(mk),
            driver: Arc::new(driver),
            peers: RwLock::new(peers.into_iter().collect()),
            notify: Notify::new(),
        });
        let (n_sync, n_recv) = (Arc::clone(&node), Arc::clone(&node));
        tokio::spawn(async move { n_sync.sync_loop(id, tick, snapshot).await });
        tokio::spawn(async move { n_recv.recv_loop(id).await });
        node
    }

    pub fn increment(&self, n: u64) { self.increment_key(0, n); }
    pub fn increment_key(&self, key: u64, n: u64) { self.local.add(key, n); self.notify.notify_one(); }
    pub fn driver(&self) -> &D { &self.driver }
    pub async fn value(&self) -> u64 { self.value_of(0).await }
    pub async fn value_of(&self, key: u64) -> u64 { self.crdt.lock().await.value(key) + self.local.peek(key) }

    async fn add_peer(&self, addr: SocketAddr) -> bool {
        if self.driver.self_addr() == Some(addr) { return false; }
        self.peers.write().await.insert(addr)
    }

    async fn random_peers(&self, k: usize) -> Vec<SocketAddr> {
        let list: Vec<_> = self.peers.read().await.iter().copied().collect();
        let mut rng = rand::thread_rng();
        list.choose_multiple(&mut rng, k).copied().collect()
    }

    async fn gossip_peers(&self) {
        let list: Vec<_> = self.peers.read().await.iter().copied().collect();
        if let Ok(enc) = encode_peers(&list) {
            let mut pkt = Vec::with_capacity(1 + enc.len());
            pkt.push(0x02);
            pkt.extend_from_slice(&enc);
            for p in self.random_peers(2).await { let _ = self.driver.send(p, &pkt).await; }
        }
    }

    async fn sync_loop(&self, id: NodeId, tick: Duration, snapshot: Option<PathBuf>) {
        self.gossip_peers().await;
        let mut anti_entropy = tokio::time::interval(Duration::from_secs(1));
        anti_entropy.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        let mut last_saved = self.crdt.lock().await.total_value();
        loop {
            let full = tokio::select! {
                _ = self.notify.notified() => { tokio::time::sleep(tick).await; false }
                _ = anti_entropy.tick() => true,
            };
            let pending = self.local.drain();
            let (delta, snap) = {
                let mut g = self.crdt.lock().await;
                for (k, v) in pending { g.increment(k, v); }
                let total = g.total_value();
                let d = g.take_delta().or_else(|| (full && total > 0).then(|| g.full_state()));
                let s = (full && snapshot.is_some() && total > last_saved).then(|| (total, g.full_state()));
                (d, s)
            };
            if let Some(Ok(enc)) = delta.map(|d| encode_key_delta(&d)) {
                let mut pkt = Vec::with_capacity(1 + enc.len());
                pkt.push(0x01);
                pkt.extend_from_slice(&enc);
                let targets = self.random_peers(2).await;
                dlog!("[node {id}] gossip {}B -> {targets:?}", pkt.len());
                for p in targets { let _ = self.driver.send(p, &pkt).await; }
            }
            if let (Some(ref path), Some((val, state))) = (&snapshot, snap) {
                if save_snapshot(path, &state).is_ok() { last_saved = val; dlog!("[node {id}] saved snapshot total={val}"); }
            }
            if full { self.gossip_peers().await; }
        }
    }

    async fn recv_loop(&self, id: NodeId) {
        while let Ok((src, bytes)) = self.driver.recv().await {
            if self.add_peer(src).await { dlog!("[node {id}] discovered peer {src}"); }
            match bytes.split_first() {
                Some((&0x01, rest)) => if let Ok(d) = decode_key_delta(rest) {
                    let mut g = self.crdt.lock().await;
                    if g.merge(&d) { dlog!("[node {id}] merged {}B, total={}", bytes.len(), g.total_value()); }
                }
                Some((&0x02, rest)) => if let Ok(list) = decode_peers(rest) {
                    for p in list { if self.add_peer(p).await { dlog!("[node {id}] learned peer {p}"); } }
                }
                _ => {}
            }
        }
    }
}
