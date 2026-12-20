//! Lab RUST-068
//! Filter retains matching items.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! filter lazily retains items whose predicate returns true. The predicate
//! receives a reference to the item; retained items keep their original type
//! and order.

fn main() {
    // Select even integers from the half-open range.
    let values: Vec<_> = (1..6).filter(|n| n % 2 == 0).collect();
    assert_eq!(values, vec![2, 4]);
}

#[test]
fn verify() {
    main();
}
