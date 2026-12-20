//! Lab RUST-176
//! Round-trip an integer in network byte order.
//! Feature introduction: Rust 1.32 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Explicit endian conversion makes byte order independent of the host
//! architecture, useful for binary protocols.

fn main() {
    let value = 0x1234u16;
    assert_eq!(value.to_be_bytes(), [0x12, 0x34]);
    // Check the observed result against the expected value value.
    assert_eq!(u16::from_be_bytes(value.to_be_bytes()), value);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
