//! Lab RUST-093
//! Return-position impl Trait hides a concrete type.
//! Feature baseline: Rust 1.26; edition 2018.
//!
//! ## Concept and practical context
//! Return-position impl Trait hides a concrete return type while exposing its
//! trait capabilities. The function chooses one concrete type; it is not a
//! boxed dynamic trait object.

fn main() {
    // Expose an iterator of i32 without naming the range type in the signature.
    fn numbers() -> impl Iterator<Item = i32> {
        1..4
    }
    assert_eq!(numbers().sum::<i32>(), 6);
}

#[test]
fn verify() {
    main();
}
