//! Lab RUST-035
//! Passing ownership consumes the caller binding.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A by-value String parameter transfers ownership into the callee. The callee
//! can consume or retain it; here it drops at return. Use &str instead if only
//! temporary access is needed.

fn main() {
    // The signature takes ownership even though this implementation only reads length.
    fn consume(s: String) -> usize {
        s.len()
    }
    assert_eq!(consume(String::from("abc")), 3);
}

#[test]
fn verify() {
    main();
}
