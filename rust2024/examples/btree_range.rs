//! Lab RUST-128
//! Query an ordered key range.
//! Feature introduction: Rust 1.17 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! BTreeMap range queries use ordered keys and explicit range bounds, unlike
//! hash-map iteration.

fn main() {
    let map = std::collections::BTreeMap::from([(1, "a"), (2, "b"), (3, "c")]);
    assert_eq!(
        // Transforms successful/present values or iterator items without requiring an explicit
        // loop; the receiver determines the semantics.
        map.range(2..).map(|(_, v)| *v).collect::<Vec<_>>(),
        ["b", "c"]
    );
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
