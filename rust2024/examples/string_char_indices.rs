//! Lab RUST-142
//! Distinguish byte offsets from characters.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! char_indices yields Unicode scalar values with UTF-8 byte offsets, not
//! character counts or grapheme-cluster indices.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let positions: Vec<_> = "aé".char_indices().collect();
    assert_eq!(positions, [(0, 'a'), (1, 'é')]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
