//! Lab RUST-338
//! Transfer elements between vectors.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! append moves all elements from the source vector to the destination and
//! leaves the source empty.

fn main() {
    let mut a = vec![1];
    let mut b = vec![2, 3];
    a.append(&mut b);
    assert_eq!(a, [1, 2, 3]);
    assert!(b.is_empty());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
