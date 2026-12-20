//! Lab RUST-377
//! Read a fixed number of bytes from a cursor.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Cursor provides Read over in-memory bytes. read_exact fills the requested
//! buffer or returns an error, unlike read which may return fewer bytes.

fn main() {
    use std::io::{Cursor, Read};
    let mut c = Cursor::new(b"abc");
    let mut out = [0; 2];
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    c.read_exact(&mut out).unwrap();
    // Check the observed result against the expected value b"ab".
    assert_eq!(&out, b"ab");
    assert!(c.read_exact(&mut out).is_err());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
