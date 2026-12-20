//! Lab RUST-112
//! Flatten generated iterators.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Flattening removes one iterator nesting level. flat_map combines
//! transformation and flattening, while flatten operates on existing nested
//! iterables.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let values: Vec<_> = (1..3).flat_map(|n| 0..n).collect();
    assert_eq!(values, [0, 0, 1]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
