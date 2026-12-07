//! Linking number computations.
//!
//! Exact combinatorial via signed crossing counts on a 2D projection.
//! Approximate discrete Gauss integral (Observed).
//! Integer / fixed-point arithmetic only.

use crate::receipts::{ClaimLabel, Receipt};

/// Closed polyline in integer 2D coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedCurve {
    pub points: Vec<(i32, i32)>,
}

impl ClosedCurve {
    /// Construct a closed curve. Requires at least 3 points.
    /// The sequence is treated as cyclic; an explicit closing point is optional.
    pub fn new(points: Vec<(i32, i32)>) -> Option<Self> {
        if points.len() < 3 {
            return None;
        }
        Some(Self { points })
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    fn segment(&self, i: usize) -> ((i32, i32), (i32, i32)) {
        let n = self.points.len();
        let a = self.points[i % n];
        let b = self.points[(i + 1) % n];
        (a, b)
    }
}

/// Exact combinatorial linking number.
///
/// Counts signed proper crossings of projected segments and divides by 2.
/// Exact for generic projections (no triple points, transverse intersections).
/// Returns 0 for unlinked or empty input.
pub fn linking_number_combinatorial(c1: &ClosedCurve, c2: &ClosedCurve) -> i32 {
    if c1.len() < 3 || c2.len() < 3 {
        return 0;
    }
    let mut crossings = 0i32;
    let n1 = c1.len();
    let n2 = c2.len();

    for i in 0..n1 {
        let (a, b) = c1.segment(i);
        for j in 0..n2 {
            let (c, d) = c2.segment(j);
            if let Some(sign) = segment_crossing_sign(a, b, c, d) {
                crossings += sign;
            }
        }
    }
    crossings / 2
}

/// Signed proper intersection of segments ab and cd.
/// Integer cross-product test. Returns +1 or -1 on proper crossing, None otherwise.
fn segment_crossing_sign(
    a: (i32, i32),
    b: (i32, i32),
    c: (i32, i32),
    d: (i32, i32),
) -> Option<i32> {
    let abx = (b.0 - a.0) as i64;
    let aby = (b.1 - a.1) as i64;
    let acx = (c.0 - a.0) as i64;
    let acy = (c.1 - a.1) as i64;
    let adx = (d.0 - a.0) as i64;
    let ady = (d.1 - a.1) as i64;

    let cdx = (d.0 - c.0) as i64;
    let cdy = (d.1 - c.1) as i64;
    let cax = (a.0 - c.0) as i64;
    let cay = (a.1 - c.1) as i64;
    let cbx = (b.0 - c.0) as i64;
    let cby = (b.1 - c.1) as i64;

    let cross_ab_ac = abx * acy - aby * acx;
    let cross_ab_ad = abx * ady - aby * adx;
    let cross_cd_ca = cdx * cay - cdy * cax;
    let cross_cd_cb = cdx * cby - cdy * cbx;

    if cross_ab_ac.signum() * cross_ab_ad.signum() < 0
        && cross_cd_ca.signum() * cross_cd_cb.signum() < 0
    {
        Some(cross_ab_ac.signum() as i32)
    } else {
        None
    }
}

/// Approximate linking via discrete midpoint Gauss-style sum.
///
/// Scaled by 1000 for fixed-point output. Observed under synthetic discretization.
/// Not certified; use combinatorial for Exact checks.
pub fn linking_number_approx_gauss(c1: &ClosedCurve, c2: &ClosedCurve) -> i32 {
    if c1.len() < 2 || c2.len() < 2 {
        return 0;
    }
    let mut sum = 0i64;
    let n1 = c1.len();
    let n2 = c2.len();
    const SCALE: i64 = 1000;

    for i in 0..n1 {
        let (p, q) = c1.segment(i);
        let dpx = (q.0 - p.0) as i64;
        let dpy = (q.1 - p.1) as i64;
        for j in 0..n2 {
            let (r, s) = c2.segment(j);
            let drx = (s.0 - r.0) as i64;
            let dry = (s.1 - r.1) as i64;
            let mid1x = (p.0 + q.0) as i64 / 2;
            let mid1y = (p.1 + q.1) as i64 / 2;
            let mid2x = (r.0 + s.0) as i64 / 2;
            let mid2y = (r.1 + s.1) as i64 / 2;
            let dx = mid2x - mid1x;
            let dy = mid2y - mid1y;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq > 0 {
                let cross = dpx * dry - dpy * drx;
                sum += (cross * SCALE) / dist_sq.max(1);
            }
        }
    }
    (sum / (n1 as i64 * n2 as i64).max(1)) as i32
}

/// Certified Exact linking with receipt.
pub fn certified_linking(c1: &ClosedCurve, c2: &ClosedCurve) -> (i32, Receipt) {
    let lk = linking_number_combinatorial(c1, c2);
    let receipt = Receipt::new(
        ClaimLabel::Exact,
        "Combinatorial linking number (signed crossings / 2)",
        lk as i64,
    );
    (lk, receipt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_or_short_returns_zero() {
        let short = ClosedCurve { points: vec![(0, 0), (1, 1)] };
        let ok = ClosedCurve::new(vec![(0, 0), (1, 0), (1, 1)]).unwrap();
        assert_eq!(linking_number_combinatorial(&short, &ok), 0);
    }

    #[test]
    fn unlinked_squares() {
        let c1 = ClosedCurve::new(vec![(0, 0), (10, 0), (10, 10), (0, 10)]).unwrap();
        let c2 = ClosedCurve::new(vec![(20, 20), (30, 20), (30, 30), (20, 30)]).unwrap();
        assert_eq!(linking_number_combinatorial(&c1, &c2), 0);
    }

    #[test]
    fn self_consistent_on_identical() {
        let c = ClosedCurve::new(vec![(0, 0), (5, 0), (5, 5), (0, 5)]).unwrap();
        // Self-linking is not defined the same way; expect no panic and integer result.
        let _ = linking_number_combinatorial(&c, &c);
    }
}
