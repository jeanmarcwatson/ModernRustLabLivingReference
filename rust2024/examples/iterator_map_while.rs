//! Lab RUST-118
//! Stop mapping at the first absent result.
//! Feature introduction: Rust 1.57 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! map_while stops producing values when its mapping returns None. Use fuse if
//! permanent exhaustion is required.

fn main() {
    let values: Vec<_> = ["1", "2", "x", "3"]
        .iter()
        .map_while(|s| s.parse::<i32>().ok())
        .collect();
    assert_eq!(values, [1, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
