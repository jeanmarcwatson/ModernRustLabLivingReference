//! Lab RUST-044
//! Tuple structs provide distinct named types.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A tuple struct creates a distinct nominal type with positional fields.
//! Wrapping u32 in Metres prevents accidental interchange with unrelated units
//! without explicit conversion.

fn main() {
    // Introduce a unit-specific type rather than a type alias.
    struct Metres(u32);
    fn distance(m: Metres) -> u32 {
        m.0
    }
    assert_eq!(distance(Metres(5)), 5);
}

#[test]
fn verify() {
    main();
}
