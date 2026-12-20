//! Lab RUST-385
//! Split slices into fixed-size array chunks.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! as_chunks uses a const generic size to return a slice of fixed-size arrays
//! plus a remainder; the size must be nonzero.

fn main() {
    let values = [1, 2, 3, 4, 5];
    let (chunks, rest) = values.as_chunks::<2>();
    assert_eq!(chunks, [[1, 2], [3, 4]]);
    assert_eq!(rest, [5]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
