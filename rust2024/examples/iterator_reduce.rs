//! Lab RUST-117
//! Reduce without an explicit initial value.
//! Feature introduction: Rust 1.51 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! reduce uses the first element as the initial accumulator and returns None
//! for empty input, unlike fold with an explicit initial value.

fn main() {
    let result = (1..5).reduce(|a, b| a * b);
    assert_eq!(result, Some(24));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
