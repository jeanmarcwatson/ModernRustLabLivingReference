//! Lab RUST-065
//! Split produces borrowed substrings.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! str::split yields borrowed substrings separated by a pattern; collecting
//! them allocates a vector of views, not copies of the text. This is not a full
//! CSV parser.

fn main() {
    // Split at commas and collect the borrowed fields.
    let fields: Vec<_> = "a,b,c".split(',').collect();
    assert_eq!(fields, vec!["a", "b", "c"]);
}

#[test]
fn verify() {
    main();
}
