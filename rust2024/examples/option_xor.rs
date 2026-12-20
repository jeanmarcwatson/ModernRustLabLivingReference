//! Lab RUST-202
//! Select exactly one present value.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! xor returns the sole present payload; two present values or two absent
//! values produce None.

fn main() {
    assert_eq!(Some(2).xor(None), Some(2));
    // Check the observed result against the expected value None.
    assert_eq!(Some(2).xor(Some(3)), None);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
