//! Lab RUST-206
//! Move optionality outside a result.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Result<Option<T>,E> becomes Option<Result<T,E>>. An Ok(None) becomes None,
//! whereas Err remains present as Some(Err).

fn main() {
    let x: Result<Option<i32>, &str> = Ok(Some(4));
    assert_eq!(x.transpose(), Some(Ok(4)));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
