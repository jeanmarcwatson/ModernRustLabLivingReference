//! Lab RUST-346
//! Multiply iterator elements.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! product multiplies items and uses the multiplicative identity for empty
//! input; integer overflow follows the arithmetic type and build settings.

fn main() {
    fn product(values: &[u32]) -> u32 {
        // Traverses through borrowed elements without consuming the collection.
        values.iter().product()
    }
    // Check the observed result against the expected value 24.
    assert_eq!(product(&[2, 3, 4]), 24);
    // Check the observed result against the expected value 1.
    assert_eq!(product(&[]), 1);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
