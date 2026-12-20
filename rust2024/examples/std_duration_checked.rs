//! Lab RUST-379
//! Detect duration subtraction underflow.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! checked_sub returns None when subtracting a larger duration rather than
//! producing a negative duration or panicking.

fn main() {
    use std::time::Duration;
    let a = Duration::from_secs(2);
    let b = Duration::from_secs(3);
    // Check the observed result against the expected value None.
    assert_eq!(a.checked_sub(b), None);
    assert_eq!(b.checked_sub(a), Some(Duration::from_secs(1)));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
