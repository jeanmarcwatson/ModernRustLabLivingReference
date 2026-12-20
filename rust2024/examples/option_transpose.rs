//! Lab RUST-103
//! Move Result outside Option.
//! Feature introduction: Rust 1.33 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Option<Result<T,E>> becomes Result<Option<T>,E>: absence is successful,
//! while an inner error propagates. This is useful when parsing optional
//! configuration.

fn main() {
    let value: Option<Result<i32, &str>> = Some(Ok(5));
    assert_eq!(value.transpose(), Ok(Some(5)));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
