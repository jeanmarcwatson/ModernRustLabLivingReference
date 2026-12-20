//! Lab RUST-150
//! Locate matching substrings.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! match_indices reports byte offsets and nonoverlapping matched substrings;
//! offsets are not character indices.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let matches: Vec<_> = "ab ab".match_indices("ab").collect();
    assert_eq!(matches, [(0, "ab"), (3, "ab")]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
