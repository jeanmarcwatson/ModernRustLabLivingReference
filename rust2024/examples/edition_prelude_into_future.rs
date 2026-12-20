//! Lab RUST-100
//! IntoFuture is available without an explicit import in edition 2024.
//! Feature baseline: Rust 1.85; edition 2024.
//!
//! ## Concept and practical context
//! IntoFuture is in the Rust 2024 prelude and converts a value into a future;
//! await uses this conversion. A future itself supports the identity
//! conversion.

fn main() {
    fn accepts<F: Future<Output = i32>>(_: F) {}
    // Call into_future without importing the trait explicitly.
    accepts(async { 42 }.into_future());
}

#[test]
fn verify() {
    main();
}
