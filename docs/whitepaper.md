# KNOT v0.2.0 — Mathematical Substrate Correction

**Author:** James Paul Jackson  
**Date:** 8 December 2026  
**Status:** For human review prior to promotion of v0.2.0  

## Summary

v0.1.0 computed planar crossing counts on 2D polylines. That quantity is not the linking number, because it lacks over/under information.  

v0.2.0 replaces the representation with oriented, closed 3D polygonal curves. The linking number is computed as  
\[
\mathrm{Lk}(C_1,C_2)=\frac12\sum\text{signed intercomponent crossings},
\]  
where the sign is the oriented crossing sign of the generic projection and the over/under decision is resolved by the relative depth at the crossing point. Degenerate inputs (zero depth difference, non-transverse crossings, odd crossing sums) are rejected rather than emitted as Exact receipts.

## Reference cases

- Unlink: two disjoint squares in separated regions → Exact 0.  
- Hopf link: interlocking squares with resolved depth → Exact ±1 (orientation-dependent).  
- Reversed orientation of one component flips the sign.  
- Translation and rotation (integer lattice-preserving) leave the integer linking number unchanged when the projection remains generic.  
- T(2,3) trefoil is a single-component knot; its knot type is distinct from pairwise linking number. No Hopf charge is inferred from a trefoil drawing.

## Discrete holonomy

Oriented edges carry inverse transport on reversed traversal. Closed paths are validated. Identity, reversal, and composition are tested. Results are independent of admissible coordinate changes that preserve the edge set.

## Computational utility

On synthetic geometric datasets the topological descriptors are compared with ordinary numerical summaries and conventional checksums. They are invariant under topology-preserving transformations and can discriminate structures that share the same checksum. They do not authenticate arbitrary payloads, uniquely identify every knot, or recover missing data.

## Evidence separation

- Mathematical correctness of the 3D signed-crossing definition and rejection of degenerates: Exact (integer arithmetic, generic-projection hypotheses documented).  
- Agreement with the Gauss linking integral on benign smooth curves (numeric quadrature): Observed.  
- Utility on synthetic datasets: Observed.  
- Application to computational memory or geometric reasoning: Open.

## Limitations

- Projection must be generic; the implementation rejects non-generic inputs.  
- Depth interpolation is linear on each edge; exact for straight segments.  
- Single-component knot polynomials (Jones, Alexander) are not computed.  
- No claim about physical hardware or quantum computing.

## Next

Human review of the corrected substrate, reference-case tests, and documentation before any v0.2.0 tag.
