//! Lab RUST-234
//! Copy overlapping ranges.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! copy_within copies a range within one slice and supports overlapping source
//! and destination, analogous to memmove for Copy elements.

fn main() {
    let mut x = [1, 2, 3, 4];
    x.copy_within(0..2, 1);
    assert_eq!(x, [1, 1, 2, 4]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
