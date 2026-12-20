//! Lab RUST-237
//! Borrow fixed-size array chunks.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! as_chunks uses a const generic size to return a slice of fixed-size arrays
//! plus a remainder; the size must be nonzero.

fn main() {
    let x = [1, 2, 3, 4, 5];
    let (chunks, rest) = x.as_chunks::<2>();
    assert_eq!(chunks, &[[1, 2], [3, 4]]);
    assert_eq!(rest, &[5]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
