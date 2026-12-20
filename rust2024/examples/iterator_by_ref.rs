//! Lab RUST-219
//! Temporarily borrow an iterator.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! by_ref lends the iterator mutably to an adapter so that the original
//! iterator can be used again after partial consumption.

fn main() {
    // Converts the receiver into an iterator; owned collections generally transfer their elements,
    // while references yield borrows.
    let mut x = [1, 2, 3, 4].into_iter();
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let a: Vec<_> = x.by_ref().take(2).collect();
    assert_eq!(a, vec![1, 2]);
    assert_eq!(x.collect::<Vec<_>>(), vec![3, 4]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
