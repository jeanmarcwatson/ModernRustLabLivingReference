//! Lab RUST-332
//! Compute set difference.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! difference is directional: it yields members of the first set absent from
//! the second.

fn main() {
    let a = std::collections::BTreeSet::from([1, 2, 3]);
    let b = std::collections::BTreeSet::from([2, 4]);
    assert_eq!(a.difference(&b).copied().collect::<Vec<_>>(), [1, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
