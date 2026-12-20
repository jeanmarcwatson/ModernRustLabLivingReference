//! Lab RUST-122
//! Remove a range and collect removed items.
//! Feature introduction: Rust 1.6 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! drain removes a range and yields owned removed elements; the vector remains
//! mutably borrowed while the drain iterator lives.

fn main() {
    let mut values = vec![1, 2, 3, 4];
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let removed: Vec<_> = values.drain(1..3).collect();
    assert_eq!(removed, [2, 3]);
    assert_eq!(values, [1, 4]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
