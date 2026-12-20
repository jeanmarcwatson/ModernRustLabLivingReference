//! Lab RUST-021
//! Boolean operators short circuit.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! The && operator short-circuits: a false left operand prevents evaluation of
//! the right. The mutation makes that evaluation rule observable. C++ built-in
//! && behaves similarly.

fn main() {
    let mut called = false;
    let result = false && {
        // This side effect must never run for the false left operand.
        called = true;
        true
    };
    assert!(!result);
    assert!(!called);
}

#[test]
fn verify() {
    main();
}
