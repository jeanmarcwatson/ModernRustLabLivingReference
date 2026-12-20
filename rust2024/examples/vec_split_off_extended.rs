//! Lab RUST-223
//! Transfer a vector suffix.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! split_off keeps the prefix in the original vector and returns an owned
//! suffix; the index may equal the length but must not exceed it.

fn main() {
    let mut x = vec![1, 2, 3];
    let y = x.split_off(1);
    assert_eq!(x, vec![1]);
    assert_eq!(y, vec![2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
