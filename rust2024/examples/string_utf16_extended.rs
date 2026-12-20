//! Lab RUST-244
//! Encode and decode UTF-16.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! UTF-16 encoding yields code units, with supplementary scalars represented by
//! surrogate pairs. Decoding can reject malformed pairs.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let x: Vec<_> = "a😀".encode_utf16().collect();
    // Check the observed result against the expected value 3.
    assert_eq!(x.len(), 3);
    // Check the observed result against the expected value "a😀".
    assert_eq!(String::from_utf16(&x).expect("valid UTF-16"), "a😀");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
