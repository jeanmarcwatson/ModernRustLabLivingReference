//! Lab RUST-246
//! Remove a byte-aligned text range.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! String drain removes a byte range whose endpoints must be UTF-8 character
//! boundaries; the iterator yields removed chars.

fn main() {
    let mut x = String::from("abcd");
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let removed: String = x.drain(1..3).collect();
    // Check the observed result against the expected value "bc".
    assert_eq!(removed, "bc");
    // Check the observed result against the expected value "ad".
    assert_eq!(x, "ad");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
