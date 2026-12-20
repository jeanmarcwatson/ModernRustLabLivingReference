//! Lab RUST-381
//! Encode a Unicode scalar into UTF-8.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A char is a Unicode scalar, not a byte. encode_utf8 writes its one-to-four-
//! byte representation into caller-provided storage.

fn main() {
    let mut buf = [0; 4];
    let encoded = 'é'.encode_utf8(&mut buf);
    assert_eq!(encoded.as_bytes(), [0xc3, 0xa9]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
