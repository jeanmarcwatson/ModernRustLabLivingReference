//! Lab RUST-018
//! Use a raw identifier for the reserved gen keyword.
//! Feature baseline: Rust 1.30; edition 2024.
//!
//! ## Concept and practical context
//! Raw identifiers use r# to refer to names that would otherwise be keywords.
//! gen is reserved in edition 2024. Useful when migrating code or calling older
//! APIs.

fn main() {
    // Keep the identifier gen despite the edition keyword reservation.
    let r#gen = 42;
    assert_eq!(r#gen, 42);
}

#[test]
fn verify() {
    main();
}
