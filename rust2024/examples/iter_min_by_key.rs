//! Lab RUST-345
//! Select a minimum using a derived key.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! min_by_key compares derived keys rather than requiring the full item to
//! implement Ord; empty input yields None.

fn main() {
    let values = ["long", "a", "mid"];
    assert_eq!(values.into_iter().min_by_key(|s| s.len()), Some("a"));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
