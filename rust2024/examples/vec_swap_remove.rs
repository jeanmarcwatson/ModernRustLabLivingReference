//! Lab RUST-225
//! Remove without preserving order.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! swap_remove fills the removed position with the last element, avoiding a
//! shift but changing order.

fn main() {
    let mut x = vec![1, 2, 3];
    // Check the observed result against the expected value 1.
    assert_eq!(x.swap_remove(0), 1);
    assert_eq!(x, vec![3, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
