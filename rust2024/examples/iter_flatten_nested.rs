//! Lab RUST-350
//! Flatten nested iterables.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Flattening removes one iterator nesting level. flat_map combines
//! transformation and flattening, while flatten operates on existing nested
//! iterables.

fn main() {
    let a = [[1, 2], [3, 4]];
    assert_eq!(a.into_iter().flatten().collect::<Vec<_>>(), [1, 2, 3, 4]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
