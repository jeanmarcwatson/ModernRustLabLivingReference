//! Lab RUST-146
//! Encode and decode UTF-16.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! UTF-16 encoding yields code units, with supplementary scalars represented by
//! surrogate pairs. Decoding can reject malformed pairs.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let units: Vec<_> = "😀".encode_utf16().collect();
    // Check the observed result against the expected value 2.
    assert_eq!(units.len(), 2);
    // Check the observed result against the expected value "😀".
    assert_eq!(String::from_utf16(&units).unwrap(), "😀");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
