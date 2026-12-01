use rand::seq::SliceRandom;
use rand::Rng;
use rust_delta_counter::codec::{decode_delta, decode_peers, encode_delta, encode_peers};
use rust_delta_counter::gcounter::GCounter;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

#[test]
fn fuzz_gcounter_commutativity_and_idempotency() {
    let mut rng = rand::thread_rng();
    for _ in 0..200 {
        let mut expected = 0u64;
        let mut nodes: Vec<_> = (1..=5).map(GCounter::new).collect();
        let mut deltas = Vec::new();
        for n in &mut nodes {
            for _ in 0..rng.gen_range(1..=10) {
                let inc = rng.gen_range(0..=10_000u64);
                n.increment(inc);
                expected += inc;
            }
            if let Some(d) = n.take_delta() { deltas.push(d); }
        }
        let (mut a, mut b) = (GCounter::new(99), GCounter::new(100));
        deltas.shuffle(&mut rng);
        for d in &deltas { a.merge(d); a.merge(d); } // duplicate merge
        deltas.shuffle(&mut rng);
        for d in &deltas { b.merge(d); }
        assert_eq!(a.value(), expected);
        assert_eq!(b.value(), expected);
    }
}

#[test]
fn fuzz_codec_never_panics_and_roundtrips() {
    let mut rng = rand::thread_rng();
    for _ in 0..1_000 {
        let len = rng.gen_range(0..=64);
        let raw: Vec<u8> = (0..len).map(|_| rng.gen()).collect();
        let _ = decode_delta(&raw);
        let _ = decode_peers(&raw);
    }
    for _ in 0..200 {
        let d: Vec<_> = (0..rng.gen_range(0..10)).map(|_| (rng.gen(), rng.gen())).collect();
        assert_eq!(decode_delta(&encode_delta(&d).unwrap()).unwrap(), d);
        let p: Vec<_> = (0..rng.gen_range(0..10)).map(|_| {
            SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::from(rng.gen::<u32>()), rng.gen()))
        }).collect();
        assert_eq!(decode_peers(&encode_peers(&p).unwrap()).unwrap(), p);
    }
}
