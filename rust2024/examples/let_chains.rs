//! Lab RUST-016
//! Combine pattern matching and conditions in edition 2024.
//! Feature baseline: Rust 1.88; edition 2024.
//!
//! ## Concept and practical context
//! Let chains combine a pattern binding with boolean conditions evaluated left
//! to right. The bound n is available to later conditions and the body. Useful
//! for validating optional readings.

fn main() {
    let reading = Some(42);
    let mut accepted = false;
    // Only evaluate the threshold when a reading is present.
    if let Some(n) = reading
        && n > 10
    {
        accepted = true;
    }
    assert!(accepted);
}

#[test]
fn verify() {
    main();
}
