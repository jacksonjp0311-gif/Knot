//! KNOT — local-first protected state machines using topological invariants.
//!
//! Crate name: `knotted_runtime`
//! Repo name: KNOT
//!
//! Layers:
//! 1. Invariant substrate (linking + discrete holonomy)
//! 2. Protected state machine
//! 3. Knotted memory space
//!
//! Zero external dependencies. Integer hot paths. Evidence-gated.

pub mod holonomy;
pub mod linking;
pub mod memory_space;
pub mod receipts;
pub mod state_machine;

pub use holonomy::{HolonomyGroup, Path, PHASE_MODULUS};
pub use linking::{ClosedCurve, certified_linking, linking_number_combinatorial};
pub use memory_space::{KnottedSpace, MemoryObject};
pub use receipts::{ClaimLabel, Receipt};
pub use state_machine::{InvariantState, ProtectedTransition, VerifyAndAccept};

/// High-level runtime façade for mutation simulation and soft-fault injection.
pub struct Runtime {
    pub space: KnottedSpace,
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            space: KnottedSpace::new(),
        }
    }

    /// Inject a soft fault (bit flip in a non-critical history stamp) and check survival.
    ///
    /// Observed under synthetic fault. Returns true if linking class is unchanged after local repair.
    pub fn inject_soft_fault_and_check(&mut self) -> bool {
        if let Some(obj) = self.space.objects.get_mut(0) {
            if let Some(h) = obj.history.last_mut() {
                *h ^= 1;
            }
        }
        let before = self.space.invariants.linking;
        self.space.local_repair();
        let after = self.space.invariants.linking;
        before == after
    }

    /// Seed a minimal linked pair for demos and tests.
    pub fn seed_demo_pair(&mut self) {
        self.space.add_object(vec![0, 10, 20, 10, 0], vec![1, 2, 3]);
        self.space.add_object(vec![5, 5, 15, 5, 5], vec![4, 5, 6]);
        if let Some(c) = self.space.extract_curve_from_histories(0, 1) {
            self.space.curves.push(c);
        }
        if let Some(c2) = ClosedCurve::new(vec![(0, 0), (30, 10), (10, 30), (0, 0)]) {
            self.space.curves.push(c2);
        }
        let _ = self.space.verify();
    }
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}
