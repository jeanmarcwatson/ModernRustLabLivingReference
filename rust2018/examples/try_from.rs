//! Lab RUST-094
//! TryFrom expresses fallible conversions.
//! Feature baseline: Rust 1.34; edition 2018.
//!
//! ## Concept and practical context
//! TryFrom expresses a fallible conversion. Converting i32 to u8 rejects values
//! outside 0..=255 rather than truncating as a numeric as cast can do.

fn main() {
    use std::convert::TryFrom;
    assert_eq!(u8::try_from(42_i32), Ok(42));
    // Check that an out-of-range positive integer is rejected.
    assert!(u8::try_from(300_i32).is_err());
    assert!(u8::try_from(-1_i32).is_err());
    assert_eq!(u8::try_from(255_i32), Ok(255));
}

#[test]
fn verify() {
    main();
}
