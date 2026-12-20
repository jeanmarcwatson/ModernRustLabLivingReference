//! Lab RUST-383
//! Detect integer overflow explicitly.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Checked arithmetic returns None when the mathematical result cannot be
//! represented, allowing explicit overflow handling.

fn main() {
    fn add(a: u8, b: u8) -> Option<u8> {
        // Returns None on overflow rather than wrapping or panicking.
        a.checked_add(b)
    }
    // Check the observed result against the expected value None.
    assert_eq!(add(250, 10), None);
    assert_eq!(add(2, 3), Some(5));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
