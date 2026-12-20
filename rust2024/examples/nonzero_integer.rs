//! Lab RUST-180
//! Represent an integer guaranteed nonzero.
//! Feature introduction: Rust 1.28 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! NonZero encodes a nonzero invariant in the type; its checked constructor
//! rejects zero and can enable compact Option representation.

fn main() {
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let value = std::num::NonZeroU32::new(7).unwrap();
    // Check the observed result against the expected value 7.
    assert_eq!(value.get(), 7);
    assert!(std::num::NonZeroU32::new(0).is_none());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
