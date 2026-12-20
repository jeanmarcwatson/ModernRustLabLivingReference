//! Lab RUST-230
//! Remove the smallest ordered entry.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! pop_first removes and returns the smallest key-value pair, or None for an
//! empty map.

fn main() {
    let mut x = std::collections::BTreeMap::from([(2, 'b'), (1, 'a')]);
    assert_eq!(x.pop_first(), Some((1, 'a')));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
