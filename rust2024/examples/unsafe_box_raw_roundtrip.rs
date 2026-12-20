//! Lab RUST-369
//! Recover ownership exactly once from a raw pointer.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Box::into_raw transfers responsibility for the allocation to the caller.
//! Reconstruct the Box exactly once with the matching pointer to avoid leaks or
//! double frees.

fn main() {
    let ptr = Box::into_raw(Box::new(42)); // SAFETY: pointer came from Box::into_raw and has not been reclaimed.
    let value = unsafe { Box::from_raw(ptr) };
    // Check the observed result against the expected value 42.
    assert_eq!(*value, 42);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
