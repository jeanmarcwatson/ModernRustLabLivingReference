//! Lab RUST-400
//! Pass a non-owning contiguous slice.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A slice reference carries a pointer and length and borrows contiguous
//! elements, comparable to std::span but with Rust lifetime and aliasing
//! checks.

fn main() {
    fn sum(values: &[i32]) -> i32 {
        // Traverses through borrowed elements without consuming the collection.
        values.iter().sum()
    }
    let values = [1, 2, 3, 4];
    // Check the observed result against the expected value 5.
    assert_eq!(sum(&values[1..3]), 5);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
