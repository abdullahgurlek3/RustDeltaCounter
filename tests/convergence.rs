use rust_delta_counter::driver::{InMemoryDriver, Mesh};
use rust_delta_counter::node::CounterNode;
use rust_delta_counter::udp_driver::UdpDriver;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

#[tokio::test]
async fn three_nodes_converge_in_memory() {
    let mesh: Mesh = Arc::new(RwLock::new(HashMap::new()));
    let addrs: Vec<SocketAddr> = (1..=3).map(|i| format!("127.0.0.1:900{i}").parse().unwrap()).collect();
    let mut nodes = Vec::new();
    for (i, &addr) in addrs.iter().enumerate() {
        let drv = InMemoryDriver::register(addr, Arc::clone(&mesh)).await;
        let peers = addrs.iter().copied().filter(|&a| a != addr).collect();
        nodes.push(CounterNode::start((i + 1) as u64, drv, peers, Duration::from_millis(10)));
    }
    for (i, n) in nodes.iter().enumerate() { n.increment((i as u64 + 1) * 100); }
    tokio::time::sleep(Duration::from_millis(80)).await;
    for n in &nodes { assert_eq!(n.value().await, 600); }
}

#[tokio::test]
async fn three_nodes_converge_over_udp() {
    let mut drvs = Vec::new();
    for _ in 0..3 { drvs.push(UdpDriver::bind("127.0.0.1:0".parse().unwrap()).await.unwrap()); }
    let addrs: Vec<_> = drvs.iter().map(|d| d.local_addr().unwrap()).collect();
    let nodes: Vec<_> = drvs.into_iter().enumerate().map(|(i, d)| {
        let peers = addrs.iter().copied().filter(|&a| a != addrs[i]).collect();
        CounterNode::start((i + 1) as u64, d, peers, Duration::from_millis(15))
    }).collect();
    for n in &nodes { n.increment(250); }
    tokio::time::sleep(Duration::from_millis(120)).await;
    for n in &nodes { assert_eq!(n.value().await, 750); }
}
