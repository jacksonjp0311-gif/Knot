//! Knotted memory space.
//!
//! Memory objects and logic fragments live as nodes whose histories yield closed curves.
//! Global linking and holonomy markers are the protected invariants.
//! Recovery is re-extraction + re-verification + local patch repair.

use crate::holonomy::{HolonomyGroup, Path};
use crate::linking::ClosedCurve;
use crate::receipts::Receipt;
use crate::state_machine::InvariantState;

#[derive(Clone, Debug)]
pub struct MemoryObject {
    pub id: usize,
    pub history: Vec<u64>,
    pub payload: Vec<u8>,
}

impl MemoryObject {
    pub fn new(id: usize, history: Vec<u64>, payload: Vec<u8>) -> Self {
        Self { id, history, payload }
    }
}

#[derive(Clone, Debug)]
pub struct KnottedSpace {
    pub objects: Vec<MemoryObject>,
    pub invariants: InvariantState,
    pub curves: Vec<ClosedCurve>,
}

impl KnottedSpace {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
            invariants: InvariantState::new(0, HolonomyGroup::identity_phase()),
            curves: Vec::new(),
        }
    }

    /// Extract a closed curve from paired version histories of two objects.
    /// Integer coordinates from the history stamps. Cyclic by construction.
    pub fn extract_curve_from_histories(&self, id_a: usize, id_b: usize) -> Option<ClosedCurve> {
        let a = self.objects.iter().find(|o| o.id == id_a)?;
        let b = self.objects.iter().find(|o| o.id == id_b)?;
        let len = a.history.len().min(b.history.len());
        if len < 3 {
            return None;
        }
        let mut pts = Vec::with_capacity(len + 1);
        for i in 0..len {
            pts.push((a.history[i] as i32, b.history[i] as i32));
        }
        if let Some(&first) = pts.first() {
            if pts.last() != Some(&first) {
                pts.push(first);
            }
        }
        ClosedCurve::new(pts)
    }

    /// Recompute linking on the first two curves and record Exact receipt.
    pub fn verify(&mut self) -> Vec<Receipt> {
        let mut out = Vec::new();
        if self.curves.len() >= 2 {
            let (lk, r) = crate::linking::certified_linking(&self.curves[0], &self.curves[1]);
            self.invariants.linking = lk;
            self.invariants.record(r.clone());
            out.push(r);
        }
        out
    }

    /// Local repair: clear extracted curves, re-extract from current histories, re-verify.
    /// No full snapshot restore.
    pub fn local_repair(&mut self) {
        self.curves.clear();
        if self.objects.len() >= 2 {
            if let Some(c) = self.extract_curve_from_histories(0, 1) {
                self.curves.push(c);
            }
            // Second synthetic partner curve for pairing (demo / test).
            if let Some(c2) = ClosedCurve::new(vec![(0, 0), (40, 10), (10, 40), (0, 0)]) {
                self.curves.push(c2);
            }
        }
        let _ = self.verify();
    }

    /// Convenience: add an object and return its id.
    pub fn add_object(&mut self, history: Vec<u64>, payload: Vec<u8>) -> usize {
        let id = self.objects.len();
        self.objects.push(MemoryObject::new(id, history, payload));
        id
    }
}

impl Default for KnottedSpace {
    fn default() -> Self {
        Self::new()
    }
}

/// Minimal path helper for holonomy checks against the space.
pub fn sample_path(space: &KnottedSpace) -> Path {
    let n = space.objects.len().max(1);
    Path::new(vec![0, n.saturating_sub(1), 0])
}
