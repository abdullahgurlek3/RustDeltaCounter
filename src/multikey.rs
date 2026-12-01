use crate::gcounter::{Delta, GCounter, NodeId};
use std::collections::{HashMap, HashSet};

pub type KeyId = u64;
pub type KeyDelta = Vec<(KeyId, Delta)>;

#[derive(Debug, Clone)]
pub struct MultiKeyCounter {
    id: NodeId,
    map: HashMap<KeyId, GCounter>,
    dirty: HashSet<KeyId>,
}

impl MultiKeyCounter {
    pub fn new(id: NodeId) -> Self {
        Self { id, map: HashMap::new(), dirty: HashSet::new() }
    }

    pub fn increment(&mut self, key: KeyId, n: u64) {
        self.map.entry(key).or_insert_with(|| GCounter::new(self.id)).increment(n);
        self.dirty.insert(key);
    }

    pub fn value(&self, key: KeyId) -> u64 {
        self.map.get(&key).map_or(0, GCounter::value)
    }

    pub fn total_value(&self) -> u64 {
        self.map.values().map(GCounter::value).sum()
    }

    pub fn full_state(&self) -> KeyDelta {
        self.map.iter().map(|(&k, c)| (k, c.full_state())).collect()
    }

    pub fn merge(&mut self, deltas: &KeyDelta) -> bool {
        let mut changed = false;
        for (key, d) in deltas {
            let c = self.map.entry(*key).or_insert_with(|| GCounter::new(self.id));
            if c.merge(d) { self.dirty.insert(*key); changed = true; }
        }
        changed
    }

    pub fn take_delta(&mut self) -> Option<KeyDelta> {
        if self.dirty.is_empty() { return None; }
        let out: KeyDelta = self.dirty.drain()
            .filter_map(|k| self.map.get_mut(&k).and_then(GCounter::take_delta).map(|d| (k, d)))
            .collect();
        (!out.is_empty()).then_some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn multikey_delta_sync() {
        let (mut a, mut b) = (MultiKeyCounter::new(1), MultiKeyCounter::new(2));
        a.increment(10, 5);
        a.increment(20, 3);
        let d = a.take_delta().unwrap();
        assert!(b.merge(&d) && !b.merge(&d));
        assert_eq!((b.value(10), b.value(20)), (5, 3));
    }
}
