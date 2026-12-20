//! Lab RUST-243
//! Escape control characters.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Escaping renders control characters as printable escape sequences; it is not
//! a general-purpose JSON or HTML encoder.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let x: String = "a\n".escape_default().collect();
    // Check the observed result against the expected value "a\\n".
    assert_eq!(x, "a\\n");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
