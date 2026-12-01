use std::collections::{HashMap, HashSet};

pub type NodeId = u64;
pub type Delta = Vec<(NodeId, u64)>;

#[derive(Debug, Clone)]
pub struct GCounter {
    id: NodeId,
    counts: HashMap<NodeId, u64>,
    dirty: HashSet<NodeId>,
}

impl GCounter {
    pub fn new(id: NodeId) -> Self {
        Self { id, counts: HashMap::new(), dirty: HashSet::new() }
    }

    pub fn increment(&mut self, n: u64) {
        if n == 0 { return; }
        *self.counts.entry(self.id).or_default() += n;
        self.dirty.insert(self.id);
    }

    pub fn value(&self) -> u64 {
        self.counts.values().sum()
    }

    pub fn merge(&mut self, delta: &Delta) -> bool {
        let mut changed = false;
        for &(node, val) in delta {
            let entry = self.counts.entry(node).or_default();
            if val > *entry {
                *entry = val;
                self.dirty.insert(node);
                changed = true;
            }
        }
        changed
    }

    pub fn take_delta(&mut self) -> Option<Delta> {
        if self.dirty.is_empty() { return None; }
        Some(self.dirty.drain().filter_map(|id| self.counts.get(&id).map(|&v| (id, v))).collect())
    }

    pub fn full_state(&self) -> Delta {
        self.counts.iter().map(|(&k, &v)| (k, v)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delta_merge_is_idempotent() {
        let (mut a, mut b) = (GCounter::new(1), GCounter::new(2));
        a.increment(5);
        b.increment(3);
        let d = a.take_delta().unwrap();
        assert!(b.merge(&d) && !b.merge(&d));
        assert_eq!(b.value(), 8);
        assert!(a.take_delta().is_none());
    }
}
