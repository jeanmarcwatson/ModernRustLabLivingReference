//! Lab RUST-227
//! Recover a stored key and value.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! remove_entry returns both the stored key and value, transferring ownership
//! out of the map.

fn main() {
    let mut x = std::collections::HashMap::from([("a", 2)]);
    assert_eq!(x.remove_entry("a"), Some(("a", 2)));
    assert!(x.is_empty());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
