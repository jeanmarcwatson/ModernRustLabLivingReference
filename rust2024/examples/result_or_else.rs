//! Lab RUST-109
//! Recover from an error with an alternative.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! or_else invokes recovery only on Err and can return a different error type.
//! It does not evaluate recovery for Ok.

fn main() {
    // Converts text through FromStr; malformed or out-of-range input can produce an error.
    let value = "bad".parse::<i32>().or_else(|_| "42".parse());
    // Check the observed result against the expected value 42.
    assert_eq!(value.unwrap(), 42);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
