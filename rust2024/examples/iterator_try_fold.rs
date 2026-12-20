//! Lab RUST-120
//! Short-circuit a fallible accumulation.
//! Feature introduction: Rust 1.27 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Fallible iteration stops at the first failure. try_fold carries an
//! accumulator; try_for_each is useful for fallible side effects.

fn main() {
    // Traverses through borrowed elements without consuming the collection.
    let result = [100u8, 200].iter().try_fold(0u8, |a, b| a.checked_add(*b));
    // Check the observed result against the expected value None.
    assert_eq!(result, None);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
