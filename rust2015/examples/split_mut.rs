//! Lab RUST-038
//! Disjoint mutable slices can coexist.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! split_at_mut creates two disjoint exclusive slice borrows. Rust cannot
//! generally prove arbitrary indexed borrows are disjoint, so this API
//! encapsulates that guarantee. The split index must be within bounds.

fn main() {
    let mut a = [1, 2, 3, 4];
    // Partition the array into nonoverlapping regions before mutation.
    let (left, right) = a.split_at_mut(2);
    left[0] = 8;
    right[0] = 9;
    assert_eq!(a, [8, 2, 9, 4]);
}

#[test]
fn verify() {
    main();
}
