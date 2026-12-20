//! Lab RUST-313
//! Accept collections through IntoIterator.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! IntoIterator accepts values that can be converted into iterators; whether
//! items are owned or borrowed depends on the supplied input type.

fn main() {
    fn total<I: IntoIterator<Item = i32>>(items: I) -> i32 {
        // Converts the receiver into an iterator; owned collections generally transfer their
        // elements, while references yield borrows.
        items.into_iter().sum()
    }
    // Check the observed result against the expected value 6.
    assert_eq!(total([1, 2, 3]), 6);
    // Check the observed result against the expected value 6.
    assert_eq!(total(1..4), 6);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
