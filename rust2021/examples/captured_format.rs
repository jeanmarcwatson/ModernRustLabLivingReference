//! Lab RUST-096
//! Format strings can capture local identifiers.
//! Feature baseline: Rust 1.58; edition 2021.
//!
//! ## Concept and practical context
//! Captured format identifiers let a format string refer to local variables by
//! name. This is formatting macro syntax, not general string interpolation.

fn main() {
    let n = 42;
    // Capture n directly from the surrounding scope.
    assert_eq!(format!("{n}"), "42");
}

#[test]
fn verify() {
    main();
}
