//! Lab RUST-303
//! Clone borrowed data only when mutation is needed.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Cow can borrow text without allocating; to_mut clones borrowed data only
//! when mutable owned storage is needed.

fn main() {
    use std::borrow::Cow;
    let mut text = Cow::Borrowed("abc");
    assert!(matches!(text, Cow::Borrowed(_)));
    // Appends an element (or character for String); growth can require reallocation.
    text.to_mut().push('d');
    // Check the observed result against the expected value "abcd".
    assert_eq!(text, "abcd");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
