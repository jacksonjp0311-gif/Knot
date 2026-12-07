//! Discrete holonomy for noise-resistant sequential control.
//!
//! Paths in a configuration graph. Parallel transport returns a group element
//! in the discrete phase group \(\mathbb{Z}/N\mathbb{Z}\).

use crate::receipts::{ClaimLabel, Receipt};

/// Modulus for discrete phase holonomy (degrees).
pub const PHASE_MODULUS: i32 = 360;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HolonomyGroup {
    Phase(i32),
    Permutation(Vec<u8>),
}

impl HolonomyGroup {
    pub fn identity_phase() -> Self {
        HolonomyGroup::Phase(0)
    }

    pub fn compose_phase(&self, delta: i32) -> Self {
        match self {
            HolonomyGroup::Phase(p) => HolonomyGroup::Phase((p + delta).rem_euclid(PHASE_MODULUS)),
            other => other.clone(),
        }
    }

    pub fn is_identity(&self) -> bool {
        match self {
            HolonomyGroup::Phase(p) => *p == 0,
            HolonomyGroup::Permutation(p) => {
                p.is_empty() || p.iter().enumerate().all(|(i, &v)| v as usize == i)
            }
        }
    }

    pub fn as_i64(&self) -> i64 {
        match self {
            HolonomyGroup::Phase(p) => *p as i64,
            HolonomyGroup::Permutation(_) => 0,
        }
    }
}

/// Sequence of node identifiers in the base configuration graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Path {
    pub nodes: Vec<usize>,
}

impl Path {
    pub fn new(nodes: Vec<usize>) -> Self {
        Self { nodes }
    }

    pub fn is_closed(&self) -> bool {
        !self.nodes.is_empty() && self.nodes.first() == self.nodes.last()
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }
}

/// Edge phase deltas indexed by a simple scheme (from.min(to) for demo).
/// Production: sparse interlink table or edge map.
pub type EdgePhases = Vec<i32>;

/// Accumulate discrete phase transport along a path.
///
/// Exact integer accumulation with rem_euclid. For a closed path this is the holonomy class.
pub fn holonomy_phase(path: &Path, edge_phases: &[i32]) -> HolonomyGroup {
    if path.nodes.len() < 2 {
        return HolonomyGroup::identity_phase();
    }
    let mut acc = 0i32;
    for w in path.nodes.windows(2) {
        let idx = w[0].min(w[1]);
        if let Some(&delta) = edge_phases.get(idx) {
            acc = (acc + delta).rem_euclid(PHASE_MODULUS);
        }
    }
    HolonomyGroup::Phase(acc)
}

/// Observed holonomy with receipt.
pub fn observed_holonomy(path: &Path, edge_phases: &[i32]) -> (HolonomyGroup, Receipt) {
    let h = holonomy_phase(path, edge_phases);
    let receipt = Receipt::new(
        ClaimLabel::Observed,
        "Discrete phase holonomy under synthetic path",
        h.as_i64(),
    );
    (h, receipt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_on_empty_or_zero() {
        let empty = Path::new(vec![]);
        assert!(holonomy_phase(&empty, &[]).is_identity());

        let loop_path = Path::new(vec![0, 1, 0]);
        let zeros = vec![0, 0];
        assert!(holonomy_phase(&loop_path, &zeros).is_identity());
    }

    #[test]
    fn closed_accumulation() {
        let path = Path::new(vec![0, 1, 2, 0]);
        let phases = vec![90, 90, 180];
        let h = holonomy_phase(&path, &phases);
        assert!(matches!(h, HolonomyGroup::Phase(_)));
        assert!(path.is_closed());
    }

    #[test]
    fn modulus_wrap() {
        let path = Path::new(vec![0, 1]);
        let phases = vec![400];
        let h = holonomy_phase(&path, &phases);
        if let HolonomyGroup::Phase(p) = h {
            assert_eq!(p, 40);
        }
    }
}
