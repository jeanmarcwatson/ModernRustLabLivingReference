//! Lab RUST-124
//! Remove adjacent duplicates.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! dedup removes consecutive equivalent elements, not all duplicates throughout
//! an unsorted vector. The key variant compares derived keys.

fn main() {
    let mut values = vec![1, 1, 2, 1];
    // Removes consecutive equal elements, not all duplicates throughout an unsorted collection.
    values.dedup();
    assert_eq!(values, [1, 2, 1]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
