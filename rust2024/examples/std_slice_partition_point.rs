//! Lab RUST-384
//! Find a boundary in a partitioned slice.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! partition_point assumes all true predicate results precede false results and
//! returns their boundary index; it does not partition the data itself.

fn main() {
    let values = [1, 2, 4, 4, 7];
    // Check the observed result against the expected value 2.
    assert_eq!(values.partition_point(|n| *n < 4), 2);
    // Check the observed result against the expected value 4.
    assert_eq!(values.partition_point(|n| *n <= 4), 4);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
