//! Lab RUST-333
//! Compute symmetric difference.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Symmetric difference includes elements present in exactly one set, excluding
//! common elements.

fn main() {
    let a = std::collections::BTreeSet::from([1, 2]);
    let b = std::collections::BTreeSet::from([2, 3]);
    assert_eq!(
        a.symmetric_difference(&b).copied().collect::<Vec<_>>(),
        [1, 3]
    );
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
