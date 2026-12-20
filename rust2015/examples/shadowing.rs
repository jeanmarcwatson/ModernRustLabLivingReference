//! Lab RUST-026
//! Shadowing can change a binding type.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Shadowing introduces a new binding with the same name and may change its
//! type. Unlike mutation, the second binding need not have the original type.
//! Useful when parsing or normalizing inputs.

fn main() {
    let value = "42";
    // Replace the visible string binding with a parsed integer binding.
    let value = value.parse::<i32>().unwrap();
    assert_eq!(value, 42);
}

#[test]
fn verify() {
    main();
}
