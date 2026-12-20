//! Lab RUST-066
//! Format creates an owned string.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! format! creates an owned String using compile-time checked formatting
//! syntax. The placeholder uses Display by default. Compare C++ std::format.

fn main() {
    let n = 42;
    // Format the integer into a new owned message.
    assert_eq!(format!("reading: {}", n), "reading: 42");
}

#[test]
fn verify() {
    main();
}
