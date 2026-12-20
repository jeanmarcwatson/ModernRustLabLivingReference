//! Lab RUST-022
//! A char represents a Unicode scalar value.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Rust char represents a Unicode scalar value, not a byte or grapheme cluster.
//! UTF-8 uses one to four bytes per scalar. C++ char normally represents a code
//! unit instead.

fn main() {
    // The accented scalar occupies two bytes when encoded as UTF-8.
    let c = 'é';
    assert_eq!(c.len_utf8(), 2);
}

#[test]
fn verify() {
    main();
}
