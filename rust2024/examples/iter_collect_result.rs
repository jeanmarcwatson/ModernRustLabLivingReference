//! Lab RUST-347
//! Short-circuit collection on a parsing error.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Collecting into Result<Vec<_>, _> stops at the first Err; successful values
//! are accumulated only if every item succeeds. Later iterator items need not
//! be evaluated.

fn main() {
    fn parse(values: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
        // Consumes the iterator and constructs the requested collection; the destination type
        // determines the FromIterator implementation.
        values.iter().map(|s| s.parse()).collect()
    }
    assert_eq!(parse(&["1", "2"]).unwrap(), [1, 2]);
    assert!(parse(&["1", "x"]).is_err());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
