//! Lab RUST-292
//! Represent a non-null pointer.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! NonNull guarantees a non-null pointer representation, not a live or
//! dereferenceable allocation. Dereferencing still requires the usual raw-
//! pointer safety conditions.

fn main() {
    let mut x = 7;
    let p = std::ptr::NonNull::from(&mut x); // SAFETY: x remains live and is not accessed concurrently.
    // Check the observed result against the expected value 7.
    assert_eq!(unsafe { *p.as_ref() }, 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
