//! Lab RUST-231
//! Find the boundary of a sorted predicate.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! partition_point assumes all true predicate results precede false results and
//! returns their boundary index; it does not partition the data itself.

fn main() {
    let x = [1, 2, 4, 5];
    // Check the observed result against the expected value 2.
    assert_eq!(x.partition_point(|v| *v < 4), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
