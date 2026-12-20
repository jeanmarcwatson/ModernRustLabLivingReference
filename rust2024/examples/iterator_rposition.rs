//! Lab RUST-216
//! Find the last matching position.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! rposition searches from the back but returns an index measured from the
//! front of the remaining iterator.

fn main() {
    let x = [2, 3, 4, 5];
    assert_eq!(x.iter().rposition(|v| v % 2 == 0), Some(2));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
