//! Lab RUST-002
//! Borrow a string without consuming it.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A &str is a borrowed UTF-8 view carrying a pointer and byte length. Passing
//! &String coerces to &str without allocation; the caller retains ownership.
//! Like std::string_view, but Rust checks the borrow lifetime.

fn main() {
    fn length(s: &str) -> usize {
        s.len()
    }
    let text = String::from("Rust");
    // Borrow the text for the call; length counts bytes, not Unicode characters.
    assert_eq!(length(&text), 4);
    assert_eq!(text, "Rust");
    // UTF-8 byte length differs from the number of scalar values.
    assert_eq!(length("é"), 2);
}

#[test]
fn verify() {
    main();
}
