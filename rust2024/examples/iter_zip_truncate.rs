//! Lab RUST-342
//! Zip stops at the shorter input.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! zip ends when either input ends; it does not report unequal lengths as an
//! error.

fn main() {
    let a = [1, 2, 3];
    let b = [4, 5];
    assert_eq!(a.into_iter().zip(b).collect::<Vec<_>>(), [(1, 4), (2, 5)]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
