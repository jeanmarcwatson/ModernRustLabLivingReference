//! Lab RUST-249
//! Clone borrowed text only when mutated.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Cow can borrow text without allocating; to_mut clones borrowed data only
//! when mutable owned storage is needed.

fn main() {
    use std::borrow::Cow;
    let mut x = Cow::Borrowed("abc");
    // Appends an element (or character for String); growth can require reallocation.
    x.to_mut().push('d');
    // Check the observed result against the expected value "abcd".
    assert_eq!(x, "abcd");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
