//! Lab RUST-078
//! Unwrap_or supplies a fallback for None.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! unwrap_or extracts a present value or returns a supplied default. The
//! default expression is evaluated eagerly; use unwrap_or_else for expensive
//! deferred work.

fn main() {
    fn value(n: Option<i32>) -> i32 {
        // Choose 7 only as the returned fallback when n is absent.
        n.unwrap_or(7)
    }
    assert_eq!(value(None), 7);
    assert_eq!(value(Some(2)), 2);
}

#[test]
fn verify() {
    main();
}
