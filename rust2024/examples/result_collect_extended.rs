//! Lab RUST-209
//! Collect fallible iterator items.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Collecting into Result<Vec<_>, _> stops at the first Err; successful values
//! are accumulated only if every item succeeds. Later iterator items need not
//! be evaluated.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let x: Result<Vec<i32>, _> = ["2", "3"].iter().map(|s| s.parse()).collect();
    assert_eq!(x.expect("valid numbers"), vec![2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
