//! Lab RUST-201
//! Combine two optional values.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! zip returns Some of a pair only when both inputs are Some. It consumes both
//! options; use as_ref first if the original owners must remain available.

fn combine(left: Option<i32>, right: Option<i32>) -> Option<(i32, i32)> {
    // Pairs corresponding items; iterator zip stops at the shorter input, while Option::zip
    // requires both operands to be Some.
    left.zip(right)
}

fn main() {
    assert_eq!(combine(Some(2), Some(3)), Some((2, 3)));
    // Check the observed result against the expected value None.
    assert_eq!(combine(Some(2), None), None);
    // Check the observed result against the expected value None.
    assert_eq!(combine(None, Some(3)), None);
    // Check the observed result against the expected value None.
    assert_eq!(combine(None, None), None);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
