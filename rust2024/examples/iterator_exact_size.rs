//! Lab RUST-218
//! Track remaining iterator length.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! ExactSizeIterator exposes the number of remaining items, not the original
//! sequence length.

fn main() {
    // Traverses through borrowed elements without consuming the collection.
    let mut x = [1, 2, 3].iter();
    // Check the observed result against the expected value 3.
    assert_eq!(x.len(), 3);
    assert_eq!(x.next(), Some(&1));
    // Check the observed result against the expected value 2.
    assert_eq!(x.len(), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
