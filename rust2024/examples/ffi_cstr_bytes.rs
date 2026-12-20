//! Lab RUST-293
//! Validate a NUL-terminated byte sequence.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! CStr validates a byte sequence with one terminating NUL and no interior
//! NULs, borrowing the bytes without allocating.

fn main() {
    // Extracts the value or panics with context; use recoverable error handling for failures
    // callers can reasonably handle.
    let x = std::ffi::CStr::from_bytes_with_nul(&[97, 98, 99, 0]).expect("valid C string");
    // Check the observed result against the expected value b"abc".
    assert_eq!(x.to_bytes(), b"abc");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
