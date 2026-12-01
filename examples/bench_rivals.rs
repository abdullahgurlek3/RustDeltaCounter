use crdt_kit::prelude::GCounter as KitGCounter;
use crdts::{CmRDT, GCounter as CrdtsGCounter};
use rust_delta_counter::gcounter::GCounter;
use rust_delta_counter::local::LocalCounter;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

const OPS: u64 = 1_000_000;

fn bench<F: FnOnce()>(name: &str, f: F) {
    let t0 = Instant::now();
    f();
    let ns = t0.elapsed().as_nanos() as f64 / OPS as f64;
    println!("{name:<36} total={:?}  ({ns:.2} ns/op)", t0.elapsed());
}

fn main() {
    println!("=== Single-Thread ({OPS} ops) ===");
    bench("RustDeltaCounter (Local+Flush)", || {
        let (loc, mut g) = (LocalCounter::new(), GCounter::new(1));
        for _ in 0..OPS { loc.add(1); }
        g.increment(loc.drain());
        assert_eq!(g.value(), OPS);
    });
    bench("crdt-kit (GCounter::increment)", || {
        let mut g = KitGCounter::new(1);
        for _ in 0..OPS { g.increment(); }
        assert_eq!(g.value(), OPS);
    });
    bench("rust-crdt (GCounter::inc+apply)", || {
        let mut g: CrdtsGCounter<u64> = CrdtsGCounter::new();
        for _ in 0..OPS { let op = g.inc(1); g.apply(op); }
    });

    println!("\n=== 4-Thread Concurrent ({OPS} ops) ===");
    bench("RustDeltaCounter (Lock-Free)", || {
        let loc = Arc::new(LocalCounter::new());
        let hs: Vec<_> = (0..4).map(|_| { let l = loc.clone(); thread::spawn(move || for _ in 0..OPS/4 { l.add(1); }) }).collect();
        for h in hs { h.join().unwrap(); }
        assert_eq!(loc.drain(), OPS);
    });
    bench("crdt-kit (Arc<Mutex>)", || {
        let g = Arc::new(Mutex::new(KitGCounter::new(1)));
        let hs: Vec<_> = (0..4).map(|_| { let c = g.clone(); thread::spawn(move || for _ in 0..OPS/4 { c.lock().unwrap().increment(); }) }).collect();
        for h in hs { h.join().unwrap(); }
    });
    bench("rust-crdt (Arc<Mutex>)", || {
        let g = Arc::new(Mutex::new(CrdtsGCounter::<u64>::new()));
        let hs: Vec<_> = (0..4).map(|_| { let c = g.clone(); thread::spawn(move || for _ in 0..OPS/4 { let mut m = c.lock().unwrap(); let op = m.inc(1); m.apply(op); }) }).collect();
        for h in hs { h.join().unwrap(); }
    });
}
