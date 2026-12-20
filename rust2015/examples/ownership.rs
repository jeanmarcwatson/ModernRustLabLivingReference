//! Lab RUST-001
//! Moving a String transfers ownership.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! String owns a UTF-8 buffer; assignment transfers its ownership without
//! cloning the bytes. The old binding cannot be read until reinitialised.
//! Unlike a moved-from C++ std::string, it is not an accessible valid-but-
//! unspecified object.

fn main() {
    let original = String::from("traffic");
    // Transfer the buffer owner; only moved will release the allocation.
    let moved = original;
    assert_eq!(moved, "traffic");
}

#[test]
fn verify() {
    main();
}
