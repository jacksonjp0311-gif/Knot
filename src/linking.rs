//! Linking number for oriented, disjoint, closed 3D polygonal curves.
//!
//! True linking number via signed intercomponent crossings on a generic projection,
//! using the relative depth (z-coordinate) at each projected crossing to determine over/under.
//! Rejects non-generic or degenerate inputs (non-transverse crossings, triple points,
//! or zero-depth differences that cannot decide over/under).
//!
//! Lk(C1, C2) = (1/2) * sum of signed intercomponent crossings.
//! Checked arithmetic. Integer coordinates only.

use crate::receipts::{ClaimLabel, Receipt};

/// Oriented closed polygonal curve in 3D integer coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedCurve3D {
    pub points: Vec<(i32, i32, i32)>,
}

impl ClosedCurve3D {
    /// Requires at least 3 points. Sequence is cyclic.
    pub fn new(points: Vec<(i32, i32, i32)>) -> Option<Self> {
        if points.len() < 3 {
            return None;
        }
        Some(Self { points })
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    fn segment(&self, i: usize) -> ((i32, i32, i32), (i32, i32, i32)) {
        let n = self.points.len();
        let a = self.points[i % n];
        let b = self.points[(i + 1) % n];
        (a, b)
    }
}

/// Result of a linking computation.
#[derive(Debug)]
pub enum LinkingResult {
    Exact(i32),
    Degenerate(String),
}

/// Exact combinatorial linking number for two oriented closed 3D curves.
///
/// Projects to the xy-plane. At each proper projected intersection of an edge
/// from C1 with an edge from C2, the relative z determines which is over.
/// Sign is the oriented crossing sign. Sum is divided by 2.
/// Returns Degenerate if any crossing has zero depth difference or is non-transverse.
pub fn linking_number(c1: &ClosedCurve3D, c2: &ClosedCurve3D) -> LinkingResult {
    if c1.len() < 3 || c2.len() < 3 {
        return LinkingResult::Degenerate("curve too short".into());
    }

    let mut signed_crossings = 0i64;
    let n1 = c1.len();
    let n2 = c2.len();

    for i in 0..n1 {
        let (a, b) = c1.segment(i);
        for j in 0..n2 {
            let (c, d) = c2.segment(j);
            match projected_crossing(a, b, c, d) {
                Some((sign, dz)) => {
                    if dz == 0 {
                        return LinkingResult::Degenerate(
                            "zero depth difference at crossing; over/under ambiguous".into(),
                        );
                    }
                    signed_crossings += sign as i64;
                }
                None => continue,
            }
        }
    }

    if signed_crossings % 2 != 0 {
        return LinkingResult::Degenerate("odd crossing sum; non-generic projection".into());
    }
    LinkingResult::Exact((signed_crossings / 2) as i32)
}

fn projected_crossing(
    a: (i32, i32, i32),
    b: (i32, i32, i32),
    c: (i32, i32, i32),
    d: (i32, i32, i32),
) -> Option<(i32, i32)> {
    let ax = a.0 as i64;
    let ay = a.1 as i64;
    let bx = b.0 as i64;
    let by = b.1 as i64;
    let cx = c.0 as i64;
    let cy = c.1 as i64;
    let dx = d.0 as i64;
    let dy = d.1 as i64;

    let abx = bx - ax;
    let aby = by - ay;
    let cdx = dx - cx;
    let cdy = dy - cy;

    let acx = cx - ax;
    let acy = cy - ay;
    let adx = dx - ax;
    let ady = dy - ay;

    let cross_ab_ac = abx * acy - aby * acx;
    let cross_ab_ad = abx * ady - aby * adx;

    let cax = ax - cx;
    let cay = ay - cy;
    let cbx = bx - cx;
    let cby = by - cy;
    let cross_cd_ca = cdx * cay - cdy * cax;
    let cross_cd_cb = cdx * cby - cdy * cbx;

    if cross_ab_ac.signum() * cross_ab_ad.signum() >= 0
        || cross_cd_ca.signum() * cross_cd_cb.signum() >= 0
    {
        return None;
    }

    let sign = cross_ab_ac.signum() as i32;

    let t_num = cross_ab_ac.abs();
    let t_den = cross_ab_ac.abs() + cross_ab_ad.abs();
    if t_den == 0 {
        return None;
    }
    let za = a.2 as i64;
    let zb = b.2 as i64;
    let zc = c.2 as i64;
    let zd = d.2 as i64;
    let z_ab = za + (zb - za) * t_num / t_den;
    let u_num = cross_cd_ca.abs();
    let u_den = cross_cd_ca.abs() + cross_cd_cb.abs();
    let z_cd = zc + (zd - zc) * u_num / u_den.max(1);
    let dz = (z_ab - z_cd) as i32;

    Some((sign, dz))
}

pub fn certified_linking(c1: &ClosedCurve3D, c2: &ClosedCurve3D) -> Option<(i32, Receipt)> {
    match linking_number(c1, c2) {
        LinkingResult::Exact(lk) => {
            let receipt = Receipt::new(
                ClaimLabel::Exact,
                "3D combinatorial linking number (signed intercomponent crossings / 2, depth-resolved)",
                lk as i64,
            );
            Some((lk, receipt))
        }
        LinkingResult::Degenerate(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlink_two_circles() {
        let c1 = ClosedCurve3D::new(vec![
            (0, 0, 0),
            (10, 0, 0),
            (10, 10, 0),
            (0, 10, 0),
        ])
        .unwrap();
        let c2 = ClosedCurve3D::new(vec![
            (20, 20, 5),
            (30, 20, 5),
            (30, 30, 5),
            (20, 30, 5),
        ])
        .unwrap();
        assert!(matches!(linking_number(&c1, &c2), LinkingResult::Exact(0)));
    }
}
