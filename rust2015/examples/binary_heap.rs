//! Lab RUST-062
//! BinaryHeap returns the largest element first.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! BinaryHeap is a max-priority queue by default; pop removes the greatest
//! item, not the oldest. Iteration is not sorted. Compare std::priority_queue.

fn main() {
    use std::collections::BinaryHeap;
    let mut heap = BinaryHeap::new();
    heap.push(2);
    heap.push(7);
    // Remove 7 despite its later insertion because it has higher priority.
    assert_eq!(heap.pop(), Some(7));
    assert_eq!(heap.pop(), Some(2));
    assert_eq!(heap.pop(), None);
}

#[test]
fn verify() {
    main();
}
