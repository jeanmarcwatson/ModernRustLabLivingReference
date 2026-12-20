//! Lab RUST-141
//! Split a string at the first delimiter.
//! Feature introduction: Rust 1.52 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! split_once returns borrowed text before and after the first delimiter, or
//! None if absent; no new String is required.

fn main() {
    let text = "key=value=extra";
    assert_eq!(text.split_once('='), Some(("key", "value=extra")));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
