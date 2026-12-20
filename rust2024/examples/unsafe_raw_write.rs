//! Lab RUST-290
//! Write through an exclusively derived raw pointer.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Writing through a raw pointer requires valid aligned writable storage and
//! compliance with aliasing rules. The pointer itself does not enforce
//! exclusive access.

fn main() {
    let mut x = 1;
    let p = &raw mut x; // SAFETY: p is valid and no competing access occurs.
    unsafe { p.write(7) };
    // Check the observed result against the expected value 7.
    assert_eq!(x, 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
