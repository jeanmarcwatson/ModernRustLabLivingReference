//! Lab RUST-025
//! Slices borrow a contiguous range.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A slice &[T] borrows a contiguous sequence without owning it; its length is
//! runtime metadata. The range excludes its upper endpoint. Comparable to
//! std::span with checked borrow validity.

fn main() {
    let values = [1, 2, 3, 4];
    // Borrow indices 1 and 2, not index 3, without copying elements.
    let part = &values[1..3];
    assert_eq!(part, &[2, 3]);
}

#[test]
fn verify() {
    main();
}
