//! Lab RUST-331
//! Split ordered map at a key.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! split_off transfers keys greater than or equal to the boundary into a new
//! ordered map.

fn main() {
    let mut m = std::collections::BTreeMap::from([(1, 10), (2, 20), (3, 30)]);
    let upper = m.split_off(&2);
    // Check the observed result against the expected value 1.
    assert_eq!(m.len(), 1);
    // Check the observed result against the expected value 2.
    assert_eq!(upper.len(), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
