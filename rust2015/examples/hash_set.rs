//! Lab RUST-059
//! Sets store unique values.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! HashSet stores unique values using hashing and equality. insert returns
//! whether the value was newly added. Comparable to std::unordered_set.

fn main() {
    use std::collections::HashSet;
    let mut set = HashSet::new();
    assert!(set.insert(3));
    // A duplicate does not increase the number of stored elements.
    assert!(!set.insert(3));
    assert_eq!(set.len(), 1);
}

#[test]
fn verify() {
    main();
}
