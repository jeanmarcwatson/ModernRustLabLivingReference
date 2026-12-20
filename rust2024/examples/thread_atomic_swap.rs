//! Lab RUST-325
//! Exchange atomic state and retrieve the old value.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Atomic swap replaces a value and returns its previous value as one atomic
//! operation; memory ordering determines synchronization with other accesses.

fn main() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let state = AtomicUsize::new(1);
    // Check the observed result against the expected value 1.
    assert_eq!(state.swap(2, Ordering::Relaxed), 1);
    // Check the observed result against the expected value 2.
    assert_eq!(state.load(Ordering::Relaxed), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
