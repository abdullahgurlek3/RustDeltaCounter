use async_trait::async_trait;
use std::collections::HashMap;
use std::io::{Error, ErrorKind, Result};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex, RwLock};

#[async_trait]
pub trait TransportDriver: Send + Sync {
    async fn send(&self, peer: SocketAddr, payload: &[u8]) -> Result<()>;
    async fn recv(&self) -> Result<(SocketAddr, Vec<u8>)>;
    fn self_addr(&self) -> Option<SocketAddr> { None }
}

pub type Mesh = Arc<RwLock<HashMap<SocketAddr, mpsc::Sender<(SocketAddr, Vec<u8>)>>>>;

pub struct InMemoryDriver {
    addr: SocketAddr,
    mesh: Mesh,
    rx: Mutex<mpsc::Receiver<(SocketAddr, Vec<u8>)>>,
}

impl InMemoryDriver {
    pub async fn register(addr: SocketAddr, mesh: Mesh) -> Self {
        let (tx, rx) = mpsc::channel(1024);
        mesh.write().await.insert(addr, tx);
        Self { addr, mesh, rx: Mutex::new(rx) }
    }
}

#[async_trait]
impl TransportDriver for InMemoryDriver {
    async fn send(&self, peer: SocketAddr, payload: &[u8]) -> Result<()> {
        let tx = self.mesh.read().await.get(&peer).cloned();
        match tx {
            Some(ch) => ch.send((self.addr, payload.to_vec())).await.map_err(|_| Error::new(ErrorKind::BrokenPipe, "closed")),
            None => Err(Error::new(ErrorKind::NotFound, "unknown peer")),
        }
    }

    async fn recv(&self) -> Result<(SocketAddr, Vec<u8>)> {
        self.rx.lock().await.recv().await.ok_or_else(|| Error::new(ErrorKind::UnexpectedEof, "closed"))
    }

    fn self_addr(&self) -> Option<SocketAddr> { Some(self.addr) }
}
