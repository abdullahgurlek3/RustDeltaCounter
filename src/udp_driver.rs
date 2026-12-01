use crate::driver::TransportDriver;
use async_trait::async_trait;
use std::io::Result;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::net::UdpSocket;

pub struct UdpDriver {
    socket: UdpSocket,
    bytes_sent: AtomicU64,
}

impl UdpDriver {
    pub async fn bind(addr: SocketAddr) -> Result<Self> {
        Ok(Self { socket: UdpSocket::bind(addr).await?, bytes_sent: AtomicU64::new(0) })
    }

    pub fn local_addr(&self) -> Result<SocketAddr> {
        self.socket.local_addr()
    }

    pub fn bytes_sent(&self) -> u64 {
        self.bytes_sent.load(Ordering::Relaxed)
    }
}

#[async_trait]
impl TransportDriver for UdpDriver {
    async fn send(&self, peer: SocketAddr, payload: &[u8]) -> Result<()> {
        let n = self.socket.send_to(payload, peer).await?;
        self.bytes_sent.fetch_add(n as u64, Ordering::Relaxed);
        Ok(())
    }

    async fn recv(&self) -> Result<(SocketAddr, Vec<u8>)> {
        let mut buf = [0u8; 2048];
        let (n, src) = self.socket.recv_from(&mut buf).await?;
        Ok((src, buf[..n].to_vec()))
    }

    fn self_addr(&self) -> Option<SocketAddr> { self.socket.local_addr().ok() }
}
