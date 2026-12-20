//! Lab RUST-004
//! Tie a returned borrow to its source.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! The lifetime parameter ties the returned reference to a, not the second
//! argument. It describes a relationship checked at compile time, not a runtime
//! timer. C++ reference returns do not express this relationship in their
//! types.

fn main() {
    // Only the first input must remain valid while the returned view is used.
    fn first<'a>(a: &'a str, _: &str) -> &'a str {
        a
    }
    assert_eq!(first("north", "south"), "north");
}

#[test]
fn verify() {
    main();
}
