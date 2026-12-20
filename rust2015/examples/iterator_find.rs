//! Lab RUST-072
//! Find returns the first matching item.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! find consumes items until the first predicate match and returns
//! Option<Item>. It short-circuits and returns None if no match exists.

fn main() {
    // Search for the first multiple of three, not every matching value.
    assert_eq!((1..8).find(|n| n % 3 == 0), Some(3));
    assert_eq!((1..3).find(|n| n % 3 == 0), None);
}

#[test]
fn verify() {
    main();
}
