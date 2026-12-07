//! Protected state machine.
//!
//! Transitions must preserve invariants or produce controlled, receipted marker updates.
//! Concurrent writers operate on local patches; linking and holonomy are the consistency witness.

use crate::holonomy::{HolonomyGroup, Path};
use crate::linking::ClosedCurve;
use crate::receipts::Receipt;

#[derive(Clone, Debug)]
pub struct InvariantState {
    pub linking: i32,
    pub holonomy: HolonomyGroup,
    pub receipts: Vec<Receipt>,
}

impl InvariantState {
    pub fn new(linking: i32, holonomy: HolonomyGroup) -> Self {
        Self {
            linking,
            holonomy,
            receipts: Vec::new(),
        }
    }

    pub fn record(&mut self, r: Receipt) {
        self.receipts.push(r);
    }

    pub fn last_receipt(&self) -> Option<&Receipt> {
        self.receipts.last()
    }
}

/// Transition that is required to be invariant-preserving (or explicitly receipted).
pub trait ProtectedTransition {
    fn apply(
        &self,
        state: &mut InvariantState,
        curves: (&ClosedCurve, &ClosedCurve),
        path: &Path,
    ) -> Result<(), String>;
}

/// Recompute and require the linking class to match.
/// Holonomy drift from identity is rejected in this minimal gate.
pub struct VerifyAndAccept;

impl ProtectedTransition for VerifyAndAccept {
    fn apply(
        &self,
        state: &mut InvariantState,
        curves: (&ClosedCurve, &ClosedCurve),
        path: &Path,
    ) -> Result<(), String> {
        use crate::holonomy::holonomy_phase;
        use crate::linking::linking_number_combinatorial;

        let new_lk = linking_number_combinatorial(curves.0, curves.1);
        let new_h = holonomy_phase(path, &[]);

        if new_lk != state.linking {
            return Err(format!(
                "Linking number class changed: {} -> {}",
                state.linking, new_lk
            ));
        }
        if !new_h.is_identity() && state.holonomy.is_identity() {
            return Err("Holonomy class drifted from identity".into());
        }
        Ok(())
    }
}
