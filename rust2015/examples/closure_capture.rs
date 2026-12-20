//! Lab RUST-074
//! Closures can borrow their environment.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A closure can capture values from its environment. This closure reads factor
//! and can borrow it; its parameter type is inferred from use. Compare a C++
//! lambda with inferred capture semantics.

fn main() {
    let factor = 3;
    // Use the surrounding factor without passing it as an explicit argument.
    let scale = |n| n * factor;
    assert_eq!(scale(4), 12);
}

#[test]
fn verify() {
    main();
}
