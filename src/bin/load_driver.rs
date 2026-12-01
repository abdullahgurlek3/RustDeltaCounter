use rust_delta_counter::node::CounterNode;
use rust_delta_counter::udp_driver::UdpDriver;
use std::time::{Duration, Instant};

#[tokio::main]
async fn main() {
    let mut drvs = Vec::new();
    for _ in 0..3 { drvs.push(UdpDriver::bind("127.0.0.1:0".parse().unwrap()).await.unwrap()); }
    let addrs: Vec<_> = drvs.iter().map(|d| d.local_addr().unwrap()).collect();
    let nodes: Vec<_> = drvs.into_iter().enumerate().map(|(i, d)| {
        let peers = addrs.iter().copied().filter(|&a| a != addrs[i]).collect();
        CounterNode::start((i + 1) as u64, d, peers, Duration::from_millis(20))
    }).collect();

    let total_ops = 300_000u64;
    let t0 = Instant::now();
    let mut handles = Vec::new();
    for n in &nodes {
        let n = n.clone();
        handles.push(tokio::spawn(async move {
            for _ in 0..(total_ops / 3) { n.increment(1); }
        }));
    }
    for h in handles { h.await.unwrap(); }
    let write_elapsed = t0.elapsed();

    loop {
        if nodes.iter().all(|_| true) {
            let mut all_eq = true;
            for n in &nodes { if n.value().await != total_ops { all_eq = false; break; } }
            if all_eq { break; }
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    let bytes: u64 = nodes.iter().map(|n| n.driver().bytes_sent()).sum();
    println!(
        "ops={total_ops} write_time={write_elapsed:?} converge_time={:?} total_udp_bytes={bytes}",
        t0.elapsed()
    );
}
