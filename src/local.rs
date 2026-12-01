use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::RwLock;

#[derive(Debug, Default)]
pub struct LocalMultiCounter(RwLock<HashMap<u64, AtomicU64>>);

impl LocalMultiCounter {
    pub fn new() -> Self { Self::default() }

    pub fn add(&self, key: u64, n: u64) {
        if let Ok(m) = self.0.read() {
            if let Some(a) = m.get(&key) { a.fetch_add(n, Ordering::Relaxed); return; }
        }
        if let Ok(mut m) = self.0.write() {
            m.entry(key).or_insert_with(|| AtomicU64::new(0)).fetch_add(n, Ordering::Relaxed);
        }
    }

    pub fn peek(&self, key: u64) -> u64 {
        self.0.read().ok().and_then(|m| m.get(&key).map(|a| a.load(Ordering::Relaxed))).unwrap_or(0)
    }

    pub fn drain(&self) -> Vec<(u64, u64)> {
        let Ok(m) = self.0.read() else { return Vec::new(); };
        m.iter().filter_map(|(&k, a)| {
            let v = a.swap(0, Ordering::AcqRel);
            (v > 0).then_some((k, v))
        }).collect()
    }
}

#[derive(Debug, Default)]
pub struct LocalCounter(AtomicU64);

impl LocalCounter {
    pub fn new() -> Self {
        Self(AtomicU64::new(0))
    }

    #[inline]
    pub fn add(&self, n: u64) {
        self.0.fetch_add(n, Ordering::Relaxed);
    }

    #[inline]
    pub fn peek(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn drain(&self) -> u64 {
        self.0.swap(0, Ordering::AcqRel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_drain() {
        let c = LocalCounter::new();
        c.add(4);
        c.add(6);
        assert_eq!(c.drain(), 10);
        assert_eq!(c.drain(), 0);
    }
}
