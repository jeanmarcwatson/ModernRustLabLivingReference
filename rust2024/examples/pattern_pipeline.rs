//! Lab RUST-390
//! Compose transformations into a pipeline.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A pipeline composes transformations so each stage receives the previous
//! output; iterator adapters can perform such composition lazily.

fn main() {
    fn pipeline(x: i32, steps: &[fn(i32) -> i32]) -> i32 {
        // Carries an accumulator through the sequence, returning the final accumulator rather than
        // a collection.
        steps.iter().fold(x, |v, f| f(v))
    }
    // Check the observed result against the expected value 12.
    assert_eq!(pipeline(2, &[|x| x + 1, |x| x * 4]), 12);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
