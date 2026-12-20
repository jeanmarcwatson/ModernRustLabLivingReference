//! Lab RUST-033
//! Copy types remain usable after assignment.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Copy types remain usable after assignment because the value is duplicated
//! implicitly. Integers implement Copy; owning String does not. Copy is a
//! semantic property, not a promise of zero cost.

fn main() {
    let a = 42;
    // Copy the integer, leaving a available for the following expression.
    let b = a;
    assert_eq!(a + b, 84);
}

#[test]
fn verify() {
    main();
}
