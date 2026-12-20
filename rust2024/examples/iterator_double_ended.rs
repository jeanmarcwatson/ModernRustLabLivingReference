//! Lab RUST-217
//! Consume from both ends.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! next and next_back consume the same remaining sequence from opposite ends;
//! elements are not yielded twice.

fn main() {
    // Converts the receiver into an iterator; owned collections generally transfer their elements,
    // while references yield borrows.
    let mut x = [1, 2, 3].into_iter();
    assert_eq!(x.next(), Some(1));
    assert_eq!(x.next_back(), Some(3));
    assert_eq!(x.next(), Some(2));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
