//! Lab RUST-147
//! Clone borrowed text only when mutation is needed.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Cow can borrow text without allocating; to_mut clones borrowed data only
//! when mutable owned storage is needed.

fn main() {
    let mut text = std::borrow::Cow::Borrowed("hello");
    // Appends an element (or character for String); growth can require reallocation.
    text.to_mut().push('!');
    // Check the observed result against the expected value "hello!".
    assert_eq!(text, "hello!");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
