//! Lab RUST-138
//! Find a boundary in partitioned data.
//! Feature introduction: Rust 1.52 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! partition_point assumes all true predicate results precede false results and
//! returns their boundary index; it does not partition the data itself.

fn main() {
    let data = [1, 2, 4, 5];
    // Check the observed result against the expected value 2.
    assert_eq!(data.partition_point(|n| *n < 4), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
