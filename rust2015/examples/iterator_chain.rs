//! Lab RUST-073
//! Chain traverses two iterators in order.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! chain yields all items of the first iterator before the second; item types
//! must agree. It does not allocate a combined collection until collect is
//! called.

fn main() {
    // Concatenate two disjoint ranges in iteration order.
    let v: Vec<_> = (1..3).chain(5..7).collect();
    assert_eq!(v, vec![1, 2, 5, 6]);
}

#[test]
fn verify() {
    main();
}
