//! Lab RUST-071
//! Enumerate pairs items with indices.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! enumerate adds a zero-based usize index to each yielded item. The index is
//! iteration position, not necessarily an original collection index after
//! filtering.

fn main() {
    // Copy the string-slice references and pair them with their positions.
    let items: Vec<_> = ["a", "b"].iter().cloned().enumerate().collect();
    assert_eq!(items, vec![(0, "a"), (1, "b")]);
}

#[test]
fn verify() {
    main();
}
