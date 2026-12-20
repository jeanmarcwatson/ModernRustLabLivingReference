//! Lab RUST-127
//! Find common set members.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! intersection yields borrowed elements present in both sets; hash-set
//! traversal order is unspecified.

fn main() {
    let a = std::collections::BTreeSet::from([1, 2]);
    let b = std::collections::BTreeSet::from([2, 3]);
    assert_eq!(a.intersection(&b).copied().collect::<Vec<_>>(), [2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
