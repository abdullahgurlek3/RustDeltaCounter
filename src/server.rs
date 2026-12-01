use crate::dlog;
use crate::driver::TransportDriver;
use crate::node::CounterNode;
use std::io::Result;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

pub async fn serve_tcp<D: TransportDriver + 'static>(
    addr: SocketAddr,
    node: Arc<CounterNode<D>>,
) -> Result<()> {
    let listener = TcpListener::bind(addr).await?;
    dlog!("[tcp] listening on {addr}");
    loop {
        let (mut sock, peer) = listener.accept().await?;
        dlog!("[tcp] client connected: {peer}");
        let n = Arc::clone(&node);
        tokio::spawn(async move {
            let mut buf = [0u8; 9];
            while sock.read_exact(&mut buf[..1]).await.is_ok() {
                match buf[0] {
                    0x00 => {
                        let v = n.value().await;
                        dlog!("[tcp] {peer} VAL -> {v}");
                        if sock.write_all(&v.to_le_bytes()).await.is_err() { break; }
                    }
                    0x01 => n.increment(1),
                    0x02 => {
                        if sock.read_exact(&mut buf[1..9]).await.is_err() { break; }
                        n.increment(u64::from_le_bytes(buf[1..9].try_into().unwrap()));
                    }
                    _ => break,
                }
            }
        });
    }
}
