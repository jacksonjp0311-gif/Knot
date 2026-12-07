# KNOT — Design Notes

Local-first protected state machines for persistent agent memory using topological invariants.

## Locked decisions (v0.1)

- **Closed-curve extraction**: Paired concurrent version histories of memory objects as integer 2D polylines (cyclic). Graph-cycle extraction over sparse interlinks is the planned next surface.
- **Holonomy group**: Discrete phases \(\mathbb{Z}/360\mathbb{Z}\) on the hot path. Finite permutations available as a second variant. Continuous groups stay out until measured.
- **Recompute policy**: Full combinatorial signed-crossing count is the Exact certified path. Discrete Gauss sum is the Observed approximate path. Barnes-Hut multipole reserved for scaling; not in the minimal core.
- **Governor integration**: Invariant check is a recommend-only gate that emits Exact/Observed receipts. Lives underneath existing evidence surfaces.
- **Fault model**: Soft faults (bit flips, torn writes in non-critical regions) that preserve topological class are tolerated. Class changes are detectable without full replay. High-conflict concurrent writes that re-tangle curves differently than a CRDT or Merkle log are the regime where protection can be weaker; quantified via the fault-injection harness.

## Claim boundaries

| Surface | Label | Notes |
|---------|-------|-------|
| Combinatorial linking number (signed crossings / 2) | Exact | Integer arithmetic, generic projections |
| Discrete phase holonomy accumulation | Exact | rem_euclid, no floating point |
| Survival under synthetic soft faults | Observed | Bit-flip / torn-write harness |
| Production resilience vs tuned CRDT/Merkle | Open | Not measured |

## Layers

1. Invariant substrate — closed curves + linking + holonomy
2. Protected state machine — invariant-preserving or receipted transitions
3. Knotted memory space — objects embedded in the complex; recovery = re-verify + local repair

Zero external dependencies. Integer / fixed-point preferred on hot paths.
