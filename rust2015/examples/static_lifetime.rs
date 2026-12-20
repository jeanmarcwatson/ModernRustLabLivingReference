//! Lab RUST-040
//! String literals have static lifetime.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A static reference can remain valid for the entire program. String literals
//! have static storage; this does not imply all references or owned Strings are
//! static.

fn main() {
    fn label() -> &'static str {
        // Return a literal whose backing storage outlives every caller.
        "ready"
    }
    assert_eq!(label(), "ready");
}

#[test]
fn verify() {
    main();
}
