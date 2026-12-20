//! Lab RUST-211
//! Concatenate two iterators.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! chain consumes the first iterator before advancing the second; it does not
//! allocate a combined collection by itself.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let x: Vec<_> = [1, 2].into_iter().chain([3, 4]).collect();
    assert_eq!(x, vec![1, 2, 3, 4]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
