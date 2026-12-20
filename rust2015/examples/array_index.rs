//! Lab RUST-024
//! Arrays have fixed length.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! An array [T; N] stores N elements of one type contiguously inline; length is
//! part of the type. Arrays cannot grow. Safe indexing checks bounds; use Vec
//! for dynamic length or a slice for a borrowed view. Compare std::array<T, N>,
//! whose operator[] is not required to check bounds.

fn main() {
    // Create three zero-initialised integers; mut permits updating an element.
    let mut values: [i32; 3] = [0; 3];
    values[1] = 7;
    assert_eq!(values, [0, 7, 0]);
    // get reports an invalid index without panicking.
    assert_eq!(values.get(3), None);
}

#[test]
fn verify() {
    main();
}
