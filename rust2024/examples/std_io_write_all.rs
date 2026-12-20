//! Lab RUST-378
//! Write a complete buffer to an in-memory sink.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! write_all retries partial writes until the entire buffer is written or an
//! error occurs; it does not imply a flush to durable storage.

fn main() {
    use std::io::Write;
    let mut out = Vec::new();
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    out.write_all(b"abc").unwrap();
    // Check the observed result against the expected value b"abc".
    assert_eq!(out, b"abc");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
