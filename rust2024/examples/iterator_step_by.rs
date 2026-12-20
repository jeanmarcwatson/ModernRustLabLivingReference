//! Lab RUST-116
//! Advance in fixed increments.
//! Feature introduction: Rust 1.28 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! step_by selects every nth element starting with the first; a zero step
//! panics.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let values: Vec<_> = (0..8).step_by(3).collect();
    assert_eq!(values, [0, 3, 6]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
