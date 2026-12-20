//! Lab RUST-064
//! Push and push_str append text.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! String is an owned growable UTF-8 buffer. push appends one char; push_str
//! appends a borrowed string slice. Growth may allocate, so existing borrows
//! constrain mutation.

fn main() {
    let mut s = String::from("a");
    s.push('b');
    // Append a sequence of UTF-8 bytes from a valid string slice.
    s.push_str("cd");
    assert_eq!(s, "abcd");
}

#[test]
fn verify() {
    main();
}
