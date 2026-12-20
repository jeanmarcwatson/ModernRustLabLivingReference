//! Lab RUST-129
//! Rotate a double-ended queue.
//! Feature introduction: Rust 1.36 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! VecDeque rotation changes logical order without changing length; the
//! rotation count must not exceed length.

fn main() {
    let mut q = std::collections::VecDeque::from([1, 2, 3]);
    q.rotate_left(1);
    assert_eq!(q.pop_front(), Some(2));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
