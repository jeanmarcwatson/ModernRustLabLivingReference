//! Lab RUST-236
//! Keep delimiters in split segments.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! split_inclusive retains matching delimiters at the end of each segment,
//! useful for parsing records with terminators.

fn main() {
    let x = [1, 0, 2, 0, 3];
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let parts: Vec<_> = x.split_inclusive(|v| *v == 0).collect();
    assert_eq!(parts, vec![&[1, 0][..], &[2, 0][..], &[3][..]]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
