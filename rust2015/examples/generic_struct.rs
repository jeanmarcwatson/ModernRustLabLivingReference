//! Lab RUST-049
//! A generic pair stores two values of the same type.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Pair<T> is a generic nominal type with two fields of the same T. Different
//! instantiations are distinct types, like C++ class template specializations.

fn main() {
    struct Pair<T>(T, T);
    let a = Pair(1, 2);
    // Instantiate the same generic definition with string slices rather than integers.
    let b = Pair("a", "b");
    assert_eq!((a.0, a.1), (1, 2));
    assert_eq!((b.0, b.1), ("a", "b"));
}

#[test]
fn verify() {
    main();
}
