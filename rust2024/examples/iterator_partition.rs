//! Lab RUST-113
//! Separate values by predicate.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! partition consumes the iterator and collects accepted and rejected elements
//! into separate collections in traversal order.

fn main() {
    let (even, odd): (Vec<_>, Vec<_>) = (0..5).partition(|n| n % 2 == 0);
    assert_eq!(even, [0, 2, 4]);
    assert_eq!(odd, [1, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
