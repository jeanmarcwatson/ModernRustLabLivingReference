//! Lab RUST-125
//! Split ownership of a vector.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! split_off keeps the prefix in the original vector and returns an owned
//! suffix; the index may equal the length but must not exceed it.

fn main() {
    let mut values = vec![1, 2, 3];
    let tail = values.split_off(1);
    assert_eq!(values, [1]);
    assert_eq!(tail, [2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
