//! Lab RUST-099
//! The 2024 prelude includes Future and IntoFuture.
//! Feature baseline: Rust 1.85; edition 2024.
//!
//! ## Concept and practical context
//! The Rust 2024 prelude includes Future, so a generic Future bound needs no
//! explicit import. The trait describes polling and its associated Output type.

fn main() {
    // Use the prelude trait name directly in the bound.
    fn accepts<F: Future<Output = i32>>(_: F) {}
    accepts(async { 42 });
}

#[test]
fn verify() {
    main();
}
