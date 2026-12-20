//! Lab RUST-196
//! Create a nul-terminated string for FFI.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! CString owns NUL-terminated bytes and rejects interior NULs so C APIs cannot
//! silently interpret a truncated string.

fn main() {
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let text = std::ffi::CString::new("hello").unwrap();
    // Check the observed result against the expected value b"hello\0".
    assert_eq!(text.as_bytes_with_nul(), b"hello\0");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
