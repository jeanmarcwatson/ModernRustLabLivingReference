//! Lab RUST-061
//! VecDeque supports both ends.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! VecDeque is a growable ring buffer supporting efficient operations at both
//! ends. Its elements need not occupy one contiguous slice. Comparable to
//! std::deque in purpose, not layout.

fn main() {
    use std::collections::VecDeque;
    let mut q = VecDeque::new();
    q.push_back(2);
    // Insert before the existing element to exercise the other end.
    q.push_front(1);
    assert_eq!(q.pop_front(), Some(1));
    assert_eq!(q.pop_back(), Some(2));
}

#[test]
fn verify() {
    main();
}
