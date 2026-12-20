//! Lab RUST-336
//! Filter map entries in place.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! retain visits entries and removes those rejected by the predicate; keys are
//! borrowed and values may be mutated.

fn main() {
    let mut m = std::collections::BTreeMap::from([(1, 10), (2, 20)]);
    m.retain(|_, v| *v > 10);
    // Check the observed result against the expected value 1.
    assert_eq!(m.len(), 1);
    assert_eq!(m.get(&2), Some(&20));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
