//! Lab RUST-121
//! Filter a vector in place.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! retain removes rejected elements while preserving relative order. retain_mut
//! additionally permits mutation during the predicate.

fn main() {
    let mut values = vec![1, 2, 3, 4];
    values.retain(|n| n % 2 == 0);
    assert_eq!(values, [2, 4]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
