//! Lab RUST-240
//! Transform a fixed-size array.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Array map consumes the array and transforms each element while preserving
//! the compile-time length.

fn main() {
    // Transforms successful/present values or iterator items without requiring an explicit loop;
    // the receiver determines the semantics.
    let x = [1, 2, 3].map(|v| v * 2);
    assert_eq!(x, [2, 4, 6]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
