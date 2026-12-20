//! Lab RUST-221
//! Filter and modify vector elements.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! retain removes rejected elements while preserving relative order. retain_mut
//! additionally permits mutation during the predicate.

fn main() {
    let mut x = vec![1, 2, 3];
    x.retain_mut(|v| {
        *v *= 2;
        *v > 2
    });
    assert_eq!(x, vec![4, 6]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
