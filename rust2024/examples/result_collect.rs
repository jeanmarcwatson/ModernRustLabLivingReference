//! Lab RUST-105
//! Stop collection at the first parse error.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Collecting into Result<Vec<_>, _> stops at the first Err; successful values
//! are accumulated only if every item succeeds. Later iterator items need not
//! be evaluated.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let values: Result<Vec<i32>, _> = ["2", "bad"].iter().map(|s| s.parse()).collect();
    assert!(values.is_err());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
