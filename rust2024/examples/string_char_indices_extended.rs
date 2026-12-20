//! Lab RUST-242
//! Locate Unicode characters by byte offset.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! char_indices yields Unicode scalar values with UTF-8 byte offsets, not
//! character counts or grapheme-cluster indices.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let x: Vec<_> = "aé".char_indices().collect();
    assert_eq!(x, vec![(0, 'a'), (1, 'é')]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
