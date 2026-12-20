//! Lab RUST-261
//! Replace a value with its default.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! mem::take replaces a value behind a mutable reference with Default::default
//! and returns the original owner.

fn main() {
    let mut x = vec![1, 2];
    let y = std::mem::take(&mut x);
    assert!(x.is_empty());
    assert_eq!(y, vec![1, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
