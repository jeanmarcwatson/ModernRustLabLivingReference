//! Lab RUST-110
//! Remove one layer of optionality.
//! Feature introduction: Rust 1.40 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! flatten collapses nested optionality: Some(Some(x)) becomes Some(x), while
//! either layer of absence yields None.

fn main() {
    let value = Some(Some(9));
    assert_eq!(value.flatten(), Some(9));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
