//! Lab RUST-144
//! Parse a hexadecimal integer.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! from_str_radix parses digits in an explicit base and returns an error for
//! invalid digits or overflow.

fn main() {
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let value = u32::from_str_radix("ff", 16).unwrap();
    // Check the observed result against the expected value 255.
    assert_eq!(value, 255);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
