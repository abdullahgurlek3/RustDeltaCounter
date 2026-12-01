use crate::gcounter::{Delta, GCounter, NodeId};

pub type PnDelta = (Delta, Delta);

#[derive(Debug, Clone)]
pub struct PNCounter {
    p: GCounter,
    n: GCounter,
}

impl PNCounter {
    pub fn new(id: NodeId) -> Self {
        Self { p: GCounter::new(id), n: GCounter::new(id) }
    }

    pub fn increment(&mut self, amt: u64) { self.p.increment(amt); }
    pub fn decrement(&mut self, amt: u64) { self.n.increment(amt); }
    pub fn value(&self) -> i64 { self.p.value() as i64 - self.n.value() as i64 }

    pub fn merge(&mut self, (dp, dn): &PnDelta) -> bool {
        self.p.merge(dp) | self.n.merge(dn)
    }

    pub fn take_delta(&mut self) -> Option<PnDelta> {
        match (self.p.take_delta(), self.n.take_delta()) {
            (None, None) => None,
            (dp, dn) => Some((dp.unwrap_or_default(), dn.unwrap_or_default())),
        }
    }

    pub fn full_state(&self) -> PnDelta { (self.p.full_state(), self.n.full_state()) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pn_delta_merge() {
        let (mut a, mut b) = (PNCounter::new(1), PNCounter::new(2));
        a.increment(10);
        b.decrement(4);
        let da = a.take_delta().unwrap();
        assert!(b.merge(&da) && !b.merge(&da));
        assert_eq!(b.value(), 6);
    }
}
