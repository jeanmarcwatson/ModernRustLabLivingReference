//! Lab RUST-152
//! Replace a borrowed value without cloning.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! mem::replace installs an explicitly supplied replacement and returns the old
//! value without dropping either during the exchange.

fn main() {
    let mut text = String::from("old");
    let old = std::mem::replace(&mut text, String::from("new"));
    // Check the observed result against the expected value "old".
    assert_eq!(old, "old");
    // Check the observed result against the expected value "new".
    assert_eq!(text, "new");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
