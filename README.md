# KNOT

Local-first Rust library for protected state machines and persistent agent memory using topological invariants.

Linking numbers and discrete holonomy act as corruption-immune markers over concurrent update histories and soft-faulted memory regions. Recovery is re-verification of invariants plus local patch repair, not constant full snapshots or external services.

Repo name: **KNOT**. Crate name: `knotted_runtime` (avoids crates.io collision with the unrelated `knot` indexer).

## Claim discipline

- Pure combinatorial linking numbers and discrete holonomy accumulation: **Exact**
- Behavior under synthetic concurrent edits and soft faults (torn writes, bit flips in non-critical regions): **Observed**
- Production resilience claims relative to well-tuned CRDTs or Merkle logs: **Open** until measured

No external APIs. No cloud. Zero unnecessary dependencies. Integer / fixed-point hot paths preferred.

## Architecture

Three layers:

1. **Invariant substrate** — closed curves extracted from memory-object version histories (or future sparse interlink cycles). Linking number \(\mathrm{lk}(\gamma_1, \gamma_2) \in \mathbb{Z}\) via signed crossing counts. Discrete holonomy as return map of parallel transport in \(\mathbb{Z}/N\mathbb{Z}\).
2. **Protected state machine** — transitions required to be invariant-preserving or to update markers under receipt. Concurrent writers on local patches; global linking/holonomy as consistency witness.
3. **Knotted memory space** — agent memory and decision state embedded in the configuration complex. Coherence checks and partial recovery via invariant verification.

See `DESIGN.md` for locked decisions.

## Modules

- `receipts` — Exact / Observed / Open labeled evidence receipts
- `linking` — combinatorial (Exact) and approximate Gauss (Observed) linking numbers
- `holonomy` — discrete phase parallel transport
- `state_machine` — protected transitions
- `memory_space` — knotted configuration space, history-to-curve extraction, local repair

## Usage

```rust
use knotted_runtime::{KnottedSpace, Runtime, ClosedCurve};

let mut space = KnottedSpace::new();
// seed MemoryObjects with version histories
// extract curves, verify invariants
let receipts = space.verify();
```

Run the demo:

```bash
cargo run --bin demo
```

It seeds linked histories, injects a soft fault, performs local repair, and reports whether the linking class survived.

## Build

```bash
cargo check
cargo test
cargo run --bin demo
```

Local-first. Evidence-gated. Recommend-only.

## License

MIT OR Apache-2.0
