//! Lab RUST-372
//! Reject interior NUL bytes in C strings.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! CString owns NUL-terminated bytes and rejects interior NULs so C APIs cannot
//! silently interpret a truncated string.

fn main() {
    use std::ffi::CString;
    fn convert(s: &str) -> Result<CString, std::ffi::NulError> {
        CString::new(s)
    }
    assert!(convert("a\0b").is_err());
    // Check the observed result against the expected value b"ab\0".
    assert_eq!(convert("ab").unwrap().as_bytes_with_nul(), b"ab\0");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
