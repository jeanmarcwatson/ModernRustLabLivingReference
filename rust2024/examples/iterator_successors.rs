//! Lab RUST-213
//! Generate values from predecessors.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! successors starts with an optional seed and computes each next value from a
//! reference to its predecessor; None ends the sequence.

fn main() {
    let x: Vec<_> = std::iter::successors(Some(1), |n| Some(n * 2))
        .take(4)
        .collect();
    assert_eq!(x, vec![1, 2, 4, 8]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
