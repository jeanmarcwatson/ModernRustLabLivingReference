//! Lab RUST-334
//! Modify heap maximum and restore ordering.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! peek_mut grants a guard to the maximum; dropping the guard restores heap
//! ordering after mutation.

fn main() {
    let mut h = std::collections::BinaryHeap::from([1, 3, 5]);
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    *h.peek_mut().unwrap() = 0;
    assert_eq!(h.pop(), Some(3));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
