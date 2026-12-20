//! Lab RUST-135
//! Sort records by a derived key.
//! Feature introduction: Rust 1.7 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! sort_by_key orders elements by a derived key and preserves relative order
//! for equal keys.

fn main() {
    let mut data = [("a", 3), ("b", 1)];
    data.sort_by_key(|r| r.1);
    // Check the observed result against the expected value "b".
    assert_eq!(data[0].0, "b");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
