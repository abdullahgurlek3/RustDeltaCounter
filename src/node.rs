use crate::codec::{decode_delta, encode_delta};
use crate::dlog;
use crate::driver::TransportDriver;
use crate::gcounter::{GCounter, NodeId};
use crate::local::LocalCounter;
use rand::seq::SliceRandom;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Mutex, Notify};

pub struct CounterNode<D: TransportDriver> {
    local: LocalCounter,
    crdt: Mutex<GCounter>,
    driver: Arc<D>,
    notify: Notify,
}

impl<D: TransportDriver + 'static> CounterNode<D> {
    pub fn start(id: NodeId, driver: D, peers: Vec<SocketAddr>, tick: Duration) -> Arc<Self> {
        dlog!("[node {id}] starting (tick={tick:?}, peers={peers:?})");
        let node = Arc::new(Self {
            local: LocalCounter::new(),
            crdt: Mutex::new(GCounter::new(id)),
            driver: Arc::new(driver),
            notify: Notify::new(),
        });
        let n_sync = Arc::clone(&node);
        tokio::spawn(async move { n_sync.sync_loop(id, peers, tick).await });
        let n_recv = Arc::clone(&node);
        tokio::spawn(async move { n_recv.recv_loop(id).await });
        node
    }

    pub fn increment(&self, n: u64) {
        self.local.add(n);
        self.notify.notify_one();
    }

    pub fn driver(&self) -> &D { &self.driver }

    pub async fn value(&self) -> u64 { self.crdt.lock().await.value() + self.local.peek() }

    async fn sync_loop(&self, id: NodeId, peers: Vec<SocketAddr>, tick: Duration) {
        let mut anti_entropy = tokio::time::interval(Duration::from_secs(1));
        anti_entropy.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            let full = tokio::select! {
                _ = self.notify.notified() => { tokio::time::sleep(tick).await; false }
                _ = anti_entropy.tick() => true,
            };
            let pending = self.local.drain();
            let delta = {
                let mut g = self.crdt.lock().await;
                g.increment(pending);
                g.take_delta().or_else(|| (full && g.value() > 0).then(|| g.full_state()))
            };
            if let Some(Ok(bytes)) = delta.map(|d| encode_delta(&d)) {
                let targets: Vec<_> = {
                    let mut rng = rand::thread_rng();
                    peers.choose_multiple(&mut rng, 2).copied().collect()
                };
                dlog!("[node {id}] gossip {}B -> {targets:?}", bytes.len());
                for p in targets { let _ = self.driver.send(p, &bytes).await; }
            }
        }
    }

    async fn recv_loop(&self, id: NodeId) {
        while let Ok(bytes) = self.driver.recv().await {
            if let Ok(d) = decode_delta(&bytes) {
                let mut g = self.crdt.lock().await;
                if g.merge(&d) { dlog!("[node {id}] merged {}B, total={}", bytes.len(), g.value()); }
            }
        }
    }
}
