//! Lab RUST-204
//! Replace an optional value through a mutable reference.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! insert overwrites any existing payload and returns a mutable reference to
//! the new value. The old payload is dropped.

fn main() {
    let mut x = None;
    // Updates the collection in place; the collection type determines ordering and replacement
    // semantics.
    *x.insert(3) += 2;
    assert_eq!(x, Some(5));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
