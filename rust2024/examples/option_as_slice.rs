//! Lab RUST-205
//! Treat an optional value as a slice.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! as_slice borrows an option as a zero- or one-element slice, allowing uniform
//! sequence processing without allocation.

fn main() {
    let x = Some(7);
    assert_eq!(x.as_slice(), &[7]);
    assert!(None::<i32>.as_slice().is_empty());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
