//! Lab RUST-080
//! Parsing returns a Result.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! str::parse uses FromStr to convert text into a requested type and returns
//! Result. Invalid text and out-of-range integers are errors rather than silent
//! truncation.

fn main() {
    assert_eq!("42".parse::<i32>().unwrap(), 42);
    // Check failure without unwrapping an invalid result.
    assert!("bad".parse::<i32>().is_err());
    assert!("2147483648".parse::<i32>().is_err());
}

#[test]
fn verify() {
    main();
}
