//! Lab RUST-374
//! Borrow a C string from a live pointer.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! CStr::from_ptr borrows a readable NUL-terminated sequence within one
//! allocation; the backing storage must remain live and unmodified for the
//! borrow.

fn main() {
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let owned = std::ffi::CString::new("abc").unwrap(); // SAFETY: owned remains alive and provides a NUL-terminated buffer.
    let borrowed = unsafe { std::ffi::CStr::from_ptr(owned.as_ptr()) };
    // Check the observed result against the expected value b"abc".
    assert_eq!(borrowed.to_bytes(), b"abc");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
