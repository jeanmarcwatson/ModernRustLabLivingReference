//! Lab RUST-151
//! Move out a value and leave its default.
//! Feature introduction: Rust 1.40 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! mem::take replaces a value behind a mutable reference with Default::default
//! and returns the original owner.

fn main() {
    let mut text = String::from("data");
    let old = std::mem::take(&mut text);
    // Check the observed result against the expected value "data".
    assert_eq!(old, "data");
    assert!(text.is_empty());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
