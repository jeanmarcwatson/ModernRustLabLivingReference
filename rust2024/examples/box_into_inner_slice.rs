//! Lab RUST-268
//! Convert a vector into a boxed slice.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! into_boxed_slice consumes the vector and returns a fixed-length owned slice,
//! discarding excess capacity if necessary.

fn main() {
    let x = vec![1, 2, 3].into_boxed_slice();
    assert_eq!(&*x, &[1, 2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
