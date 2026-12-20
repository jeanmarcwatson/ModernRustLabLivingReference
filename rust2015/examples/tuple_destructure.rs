//! Lab RUST-023
//! Destructure heterogeneous tuples.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Tuples group heterogeneous values without naming a new type. A tuple pattern
//! binds each component by position, similar to C++ structured bindings. Non-
//! Copy fields may be moved by destructuring.

fn main() {
    // Bind the string and integer components in a single pattern.
    let (name, count) = ("sensor", 3);
    assert_eq!((name, count), ("sensor", 3));
}

#[test]
fn verify() {
    main();
}
