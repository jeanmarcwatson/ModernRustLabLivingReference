//! Lab RUST-302
//! Split exclusive borrows into disjoint regions.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! split_at_mut proves disjointness by construction and returns two exclusive
//! slices; overlapping mutable references would violate Rust aliasing rules.

fn main() {
    let mut data = [1, 2, 3, 4];
    // Creates disjoint mutable slices, allowing simultaneous exclusive access to nonoverlapping
    // regions.
    let (left, right) = data.split_at_mut(2);
    left[0] = 9;
    right[0] = 8;
    assert_eq!(data, [9, 2, 8, 4]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
