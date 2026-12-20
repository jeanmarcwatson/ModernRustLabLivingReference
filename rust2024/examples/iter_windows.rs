//! Lab RUST-348
//! Compare overlapping windows.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! windows yields overlapping borrowed slices of a nonzero size; it does not
//! copy elements or allow overlapping mutable borrows.

fn main() {
    let a = [1, 4, 9];
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let differences: Vec<_> = a.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(differences, [3, 5]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
