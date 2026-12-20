//! Lab RUST-212
//! Repeat a finite sequence.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! cycle repeats a cloneable iterator indefinitely when nonempty. Bound
//! consumption with take to avoid an endless collection.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let x: Vec<_> = [1, 2].into_iter().cycle().take(5).collect();
    assert_eq!(x, vec![1, 2, 1, 2, 1]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
