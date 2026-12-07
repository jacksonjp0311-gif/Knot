//! KNOT demo — topological invariant survival under soft faults.
//!
//! Seeds concurrent-style version histories, extracts curves, verifies linking,
//! injects a soft fault, performs local repair, and reports class survival.
//!
//! ```text
//! cargo run --bin demo
//! ```

use knotted_runtime::Runtime;

fn main() {
    println!("KNOT — topological invariant survival under soft faults\n");

    let mut rt = Runtime::new();
    rt.seed_demo_pair();

    println!("Initial state:");
    println!("  linking number: {}", rt.space.invariants.linking);
    if let Some(r) = rt.space.invariants.last_receipt() {
        println!("  receipt: [{}] {} = {}", r.label, r.description, r.value);
    }
    println!("  objects: {}", rt.space.objects.len());
    println!("  curves:  {}\n", rt.space.curves.len());

    let survived = rt.inject_soft_fault_and_check();

    println!("After soft-fault injection + local repair:");
    println!("  linking number: {}", rt.space.invariants.linking);
    println!(
        "  invariant survival: {} (Observed under synthetic bit-flip)",
        if survived {
            "YES"
        } else {
            "NO — class change detected"
        }
    );

    println!("\nClaim discipline:");
    println!("  combinatorial linking: Exact");
    println!("  fault-injection survival: Observed");
    println!("  production resilience: Open");
}
