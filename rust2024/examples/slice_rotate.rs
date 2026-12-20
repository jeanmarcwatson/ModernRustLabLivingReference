//! Lab RUST-136
//! Rotate elements in place.
//! Feature introduction: Rust 1.26 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Rotation rearranges elements in place without changing length; left rotation
//! moves the prefix to the end.

fn main() {
    let mut data = [1, 2, 3];
    data.rotate_right(1);
    assert_eq!(data, [3, 1, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
