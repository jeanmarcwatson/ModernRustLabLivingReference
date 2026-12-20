//! Lab RUST-130
//! Build a minimum heap using Reverse.
//! Feature introduction: Rust 1.19 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! BinaryHeap is a max-heap by default; Reverse reverses comparison to expose
//! the minimum first.

fn main() {
    let mut heap = std::collections::BinaryHeap::new();
    // Appends an element (or character for String); growth can require reallocation.
    heap.push(std::cmp::Reverse(8));
    heap.push(std::cmp::Reverse(2));
    assert_eq!(heap.pop(), Some(std::cmp::Reverse(2)));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
