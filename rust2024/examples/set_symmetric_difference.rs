//! Lab RUST-229
//! Find elements exclusive to either set.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Symmetric difference includes elements present in exactly one set, excluding
//! common elements.

fn main() {
    use std::collections::BTreeSet;
    let a = BTreeSet::from([1, 2]);
    let b = BTreeSet::from([2, 3]);
    assert_eq!(
        a.symmetric_difference(&b).copied().collect::<Vec<_>>(),
        vec![1, 3]
    );
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
