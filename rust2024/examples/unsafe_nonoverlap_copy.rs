//! Lab RUST-367
//! Copy between disjoint initialized arrays.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! copy_nonoverlapping requires valid aligned source and destination ranges
//! that do not overlap. It copies bytes without invoking Clone; ownership of
//! non-Copy values needs special care.

fn main() {
    let a = [1, 2, 3];
    let mut b = [0; 3]; // SAFETY: arrays are distinct and both contain three aligned elements.
    unsafe { std::ptr::copy_nonoverlapping(a.as_ptr(), b.as_mut_ptr(), a.len()) };
    // Check the observed result against the expected value b.
    assert_eq!(a, b);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
