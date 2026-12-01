use crate::dlog;
use crate::driver::TransportDriver;
use crate::node::CounterNode;
use std::io::Result;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn u64_le(b: &[u8]) -> u64 { u64::from_le_bytes(b.try_into().unwrap()) }

pub async fn serve_tcp<D: TransportDriver + 'static>(addr: SocketAddr, node: Arc<CounterNode<D>>) -> Result<()> {
    let listener = TcpListener::bind(addr).await?;
    dlog!("[tcp] listening on {addr}");
    loop {
        let (mut sock, peer) = listener.accept().await?;
        dlog!("[tcp] client connected: {peer}");
        let n = Arc::clone(&node);
        tokio::spawn(async move {
            let mut buf = [0u8; 17];
            while sock.read_exact(&mut buf[..1]).await.is_ok() {
                match buf[0] {
                    0x00 => {
                        let v = n.value().await;
                        dlog!("[tcp] {peer} VAL(0) -> {v}");
                        if sock.write_all(&v.to_le_bytes()).await.is_err() { break; }
                    }
                    0x01 => n.increment(1),
                    0x02 => {
                        if sock.read_exact(&mut buf[1..9]).await.is_err() { break; }
                        n.increment(u64_le(&buf[1..9]));
                    }
                    0x10 => {
                        if sock.read_exact(&mut buf[1..9]).await.is_err() { break; }
                        let v = n.value_of(u64_le(&buf[1..9])).await;
                        dlog!("[tcp] {peer} VAL({}) -> {v}", u64_le(&buf[1..9]));
                        if sock.write_all(&v.to_le_bytes()).await.is_err() { break; }
                    }
                    0x11 => {
                        if sock.read_exact(&mut buf[1..9]).await.is_err() { break; }
                        n.increment_key(u64_le(&buf[1..9]), 1);
                    }
                    0x12 => {
                        if sock.read_exact(&mut buf[1..17]).await.is_err() { break; }
                        n.increment_key(u64_le(&buf[1..9]), u64_le(&buf[9..17]));
                    }
                    _ => break,
                }
            }
        });
    }
}
