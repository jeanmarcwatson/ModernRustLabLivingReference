//! Lab RUST-092
//! Atomic operations update a shared integer.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Atomic fetch_add performs a read-modify-write and returns the previous
//! value. Relaxed ordering guarantees atomicity but does not publish unrelated
//! memory. Appropriate for independent statistics counters.

fn main() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let count = AtomicUsize::new(0);
    // Add two atomically and verify the previous value was zero.
    assert_eq!(count.fetch_add(2, Ordering::Relaxed), 0);
    assert_eq!(count.load(Ordering::Relaxed), 2);
}

#[test]
fn verify() {
    main();
}
