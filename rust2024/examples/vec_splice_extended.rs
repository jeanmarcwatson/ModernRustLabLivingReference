//! Lab RUST-222
//! Replace a vector range.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! splice replaces a range with an iterator of new elements and yields removed
//! elements. Replacement length may differ from the removed range.

fn main() {
    let mut x = vec![1, 2, 3, 4];
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let old: Vec<_> = x.splice(1..3, [8, 9]).collect();
    assert_eq!(old, vec![2, 3]);
    assert_eq!(x, vec![1, 8, 9, 4]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
