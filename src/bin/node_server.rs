use rust_delta_counter::node::CounterNode;
use rust_delta_counter::server::serve_tcp;
use rust_delta_counter::udp_driver::UdpDriver;
use std::env;
use std::net::SocketAddr;
use std::time::Duration;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let id: u64 = env::var("NODE_ID").unwrap_or_else(|_| "1".into()).parse().unwrap();
    let udp_addr: SocketAddr = env::var("UDP_ADDR").unwrap_or_else(|_| "0.0.0.0:7000".into()).parse().unwrap();
    let tcp_addr: SocketAddr = env::var("TCP_ADDR").unwrap_or_else(|_| "0.0.0.0:7001".into()).parse().unwrap();
    let tick_ms: u64 = env::var("TICK_MS").unwrap_or_else(|_| "50".into()).parse().unwrap();

    let raw_peers: Vec<_> = env::var("PEERS").unwrap_or_default()
        .split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect();
    let mut peers = Vec::new();
    for raw in raw_peers {
        for _ in 0..20 {
            if let Ok(mut addrs) = tokio::net::lookup_host(&raw).await {
                if let Some(a) = addrs.next() { peers.push(a); break; }
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    let drv = UdpDriver::bind(udp_addr).await?;
    let snap = env::var("SNAPSHOT_PATH").ok().filter(|s| !s.is_empty()).map(std::path::PathBuf::from);
    let node = CounterNode::start_with_snapshot(id, drv, peers, Duration::from_millis(tick_ms), snap);
    serve_tcp(tcp_addr, node).await
}
