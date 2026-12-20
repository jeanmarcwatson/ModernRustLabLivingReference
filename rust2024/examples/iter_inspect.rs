//! Lab RUST-343
//! Observe elements without changing them.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! inspect borrows each yielded item without transforming it. Its side effects
//! occur only when the iterator is consumed.

fn main() {
    let mut seen = Vec::new();
    // Appends an element (or character for String); growth can require reallocation.
    let total: i32 = (1..4).inspect(|n| seen.push(*n)).sum();
    assert_eq!(seen, [1, 2, 3]);
    // Check the observed result against the expected value 6.
    assert_eq!(total, 6);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
