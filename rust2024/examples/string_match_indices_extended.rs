//! Lab RUST-248
//! Find all non-overlapping matches.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! match_indices reports byte offsets and nonoverlapping matched substrings;
//! offsets are not character indices.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let x: Vec<_> = "ab ab".match_indices("ab").collect();
    assert_eq!(x, vec![(0, "ab"), (3, "ab")]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
