//! Lab RUST-145
//! Render control characters visibly.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Escaping renders control characters as printable escape sequences; it is not
//! a general-purpose JSON or HTML encoder.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let escaped: String = "a\n".escape_default().collect();
    // Check the observed result against the expected value "a\\n".
    assert_eq!(escaped, "a\\n");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
