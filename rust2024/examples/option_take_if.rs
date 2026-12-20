//! Lab RUST-203
//! Remove a value conditionally.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! take_if passes a mutable reference to the payload to the predicate. A false
//! result leaves the payload in place, including any mutation performed by the
//! predicate.

fn main() {
    let mut x = Some(4);
    assert_eq!(x.take_if(|v| *v > 3), Some(4));
    // Check the observed result against the expected value None.
    assert_eq!(x, None);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
