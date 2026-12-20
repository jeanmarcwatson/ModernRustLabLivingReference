//! Lab RUST-063
//! String length counts bytes rather than characters.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! String stores valid UTF-8. len counts bytes, while chars iterates Unicode
//! scalar values, not user-perceived graphemes. Indexing a String by integer is
//! not supported.

fn main() {
    let s = String::from("é");
    // The accented scalar occupies two bytes despite being one scalar.
    assert_eq!(s.len(), 2);
    assert_eq!(s.chars().count(), 1);
}

#[test]
fn verify() {
    main();
}
