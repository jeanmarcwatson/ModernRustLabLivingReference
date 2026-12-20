//! Lab RUST-228
//! Find shared set elements.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! intersection yields borrowed elements present in both sets; hash-set
//! traversal order is unspecified.

fn main() {
    use std::collections::BTreeSet;
    let a = BTreeSet::from([1, 2]);
    let b = BTreeSet::from([2, 3]);
    assert_eq!(a.intersection(&b).copied().collect::<Vec<_>>(), vec![2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
