//! Lab RUST-081
//! Checked arithmetic reports overflow.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! checked_add returns None on overflow rather than panicking or wrapping.
//! Useful for counters and size calculations where overflow must be handled
//! explicitly.

fn main() {
    // Adding one exceeds the representable range of u8.
    assert_eq!(u8::MAX.checked_add(1), None);
    assert_eq!(2_u8.checked_add(3), Some(5));
}

#[test]
fn verify() {
    main();
}
