//! Lab RUST-233
//! Rotate elements in place.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Rotation rearranges elements in place without changing length; left rotation
//! moves the prefix to the end.

fn main() {
    let mut x = [1, 2, 3, 4];
    x.rotate_left(2);
    assert_eq!(x, [3, 4, 1, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
