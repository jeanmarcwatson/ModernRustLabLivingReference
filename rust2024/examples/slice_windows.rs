//! Lab RUST-131
//! Inspect overlapping windows.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! windows yields overlapping borrowed slices of a nonzero size; it does not
//! copy elements or allow overlapping mutable borrows.

fn main() {
    let data = [1, 3, 6];
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let gaps: Vec<_> = data.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(gaps, [2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
