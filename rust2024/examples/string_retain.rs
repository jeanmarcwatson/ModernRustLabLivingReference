//! Lab RUST-247
//! Filter characters in place.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! String retain filters Unicode scalar values in place, preserving valid UTF-8
//! and relative order.

fn main() {
    let mut x = String::from("a1b2");
    x.retain(char::is_alphabetic);
    // Check the observed result against the expected value "ab".
    assert_eq!(x, "ab");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
