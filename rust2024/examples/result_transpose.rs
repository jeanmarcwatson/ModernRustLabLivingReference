//! Lab RUST-104
//! Move Option outside Result.
//! Feature introduction: Rust 1.33 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Result<Option<T>,E> becomes Option<Result<T,E>>. An Ok(None) becomes None,
//! whereas Err remains present as Some(Err).

fn main() {
    let value: Result<Option<i32>, &str> = Ok(Some(5));
    assert_eq!(value.transpose(), Some(Ok(5)));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
