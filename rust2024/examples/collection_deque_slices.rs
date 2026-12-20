//! Lab RUST-335
//! Inspect the two backing slices of a deque.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A ring buffer may wrap around its allocation, so as_slices returns two
//! slices in logical order rather than promising one contiguous region.

fn main() {
    let q = std::collections::VecDeque::from([1, 2, 3]);
    let (a, b) = q.as_slices();
    assert_eq!(a.iter().chain(b).copied().collect::<Vec<_>>(), [1, 2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
