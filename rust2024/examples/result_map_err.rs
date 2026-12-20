//! Lab RUST-107
//! Translate error types at a boundary.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! map_err transforms only the error payload, useful when adapting lower-level
//! errors to a domain-specific error type.

fn main() {
    let value = "bad".parse::<i32>().map_err(|_| "invalid number");
    assert_eq!(value, Err("invalid number"));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
