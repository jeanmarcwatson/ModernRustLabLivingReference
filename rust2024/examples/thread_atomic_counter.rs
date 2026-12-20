//! Lab RUST-326
//! Count events across scoped workers.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Atomic increments avoid lost updates between workers. Relaxed ordering is
//! sufficient for an isolated counter when joining workers establishes
//! completion.

fn main() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let count = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                // Atomically adds and returns the previous value; the ordering controls
                // synchronization with other operations.
                count.fetch_add(1, Ordering::Relaxed);
            });
        }
    });
    // Check the observed result against the expected value 4.
    assert_eq!(count.load(Ordering::Relaxed), 4);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
