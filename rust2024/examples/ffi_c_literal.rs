//! Lab RUST-294
//! Use a C string literal.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A C string literal produces a static CStr with a terminating NUL; interior
//! NULs are rejected by the compiler.

fn main() {
    let x = c"abc";
    // Check the observed result against the expected value b"abc\0".
    assert_eq!(x.to_bytes_with_nul(), b"abc\0");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
