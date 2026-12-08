# KNOT

Local-first Rust library for topological invariants on oriented closed curves, intended for eventual use as structural markers in computational memory and geometric reasoning.

**v0.2.0 (in review):** Replaces the planar crossing count of v0.1.0 with a mathematically correct linking number for oriented, disjoint, closed 3D polygonal curves. Over/under is resolved by relative depth. Degenerate inputs are rejected.

## Claim discipline

- 3D combinatorial linking number (signed intercomponent crossings / 2, depth-resolved): **Exact** on generic projections
- Rejection of ambiguous or degenerate inputs: **Exact**
- Agreement with Gauss linking integral on benign curves: **Observed**
- Utility as complementary descriptor on synthetic data: **Observed**
- Application to computational memory: **Open**

No external APIs. No cloud. Integer arithmetic on the hot path.

## Modules

- `linking` — 3D signed-crossing linking number with depth resolution
- `holonomy` — discrete oriented parallel transport with inverse on reversal
- `receipts` — Exact / Observed / Open labeled evidence
- `state_machine`, `memory_space` — unchanged from v0.1.0 pending review

## Build

```bash
cargo check
cargo test
cargo run --bin demo
```

## License

MIT OR Apache-2.0 (unchanged)

See `docs/whitepaper.md` for the mathematical correction and evidence boundaries.
