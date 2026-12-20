//! Lab RUST-057
//! Vec insertion and removal.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Vec owns a growable contiguous buffer. push may reallocate, while pop
//! returns Option<T> and transfers the removed element. Compare std::vector
//! with explicit empty handling.

fn main() {
    let mut v = Vec::new();
    v.push(1);
    v.push(2);
    // Remove the last element and verify its returned value.
    assert_eq!(v.pop(), Some(2));
    assert_eq!(v, vec![1]);
}

#[test]
fn verify() {
    main();
}
