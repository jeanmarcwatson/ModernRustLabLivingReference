//! Lab RUST-055
//! Derive generates standard trait implementations.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! derive generates trait implementations from the fields when supported. Debug
//! enables diagnostic formatting, PartialEq equality, and Clone explicit
//! duplication. Deriving Clone does not imply Copy.

fn main() {
    // Request the three implementations needed by the assertion and clone call.
    #[derive(Debug, PartialEq, Clone)]
    struct Point(i32);
    let p = Point(4);
    assert_eq!(p.clone(), p);
}

#[test]
fn verify() {
    main();
}
