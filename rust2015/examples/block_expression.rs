//! Lab RUST-027
//! A block returns its final expression.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A block is an expression whose final expression without a semicolon supplies
//! its value. Local bindings are scoped to the block. Unlike a normal C++
//! compound statement, the block directly produces a value.

fn main() {
    let value = {
        let base = 6;
        // The tail expression supplies the block result; a semicolon would yield unit.
        base * 7
    };
    assert_eq!(value, 42);
}

#[test]
fn verify() {
    main();
}
