//! Lab RUST-169
//! Read bytes from an in-memory stream.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Cursor provides Read over in-memory bytes. read_exact fills the requested
//! buffer or returns an error, unlike read which may return fewer bytes.

fn main() {
    use std::io::Read;
    let mut cursor = std::io::Cursor::new(b"abc");
    let mut buf = [0; 2];
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    cursor.read_exact(&mut buf).unwrap();
    // Check the observed result against the expected value b"ab".
    assert_eq!(&buf, b"ab");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
