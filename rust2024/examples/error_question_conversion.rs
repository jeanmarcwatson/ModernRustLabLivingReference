//! Lab RUST-352
//! Propagate converted errors with question mark.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! The question-mark operator returns early on failure and converts the error
//! through From when required by the enclosing Result type.

fn main() {
    fn parse(s: &str) -> Result<i32, Box<dyn std::error::Error>> {
        Ok(s.parse::<i32>()?)
    }
    // Check the observed result against the expected value 42.
    assert_eq!(parse("42").unwrap(), 42);
    assert!(parse("x").is_err());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
