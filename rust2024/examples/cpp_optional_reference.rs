//! Lab RUST-397
//! Represent a nullable borrowed reference.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Option<&T> expresses an optional shared borrow without a null dereference;
//! the lifetime still constrains how long the reference may be used.

fn main() {
    fn first(values: &[i32]) -> Option<&i32> {
        values.first()
    }
    assert_eq!(first(&[7]), Some(&7));
    // Check the observed result against the expected value None.
    assert_eq!(first(&[]), None);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
