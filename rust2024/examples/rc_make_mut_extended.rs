//! Lab RUST-264
//! Clone shared data on mutation.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Rc::make_mut provides mutable access, cloning the payload if other strong
//! owners exist. Rc is intended for single-threaded sharing.

fn main() {
    use std::rc::Rc;
    let mut a = Rc::new(vec![1]);
    let b = Rc::clone(&a);
    Rc::make_mut(&mut a).push(2);
    assert_eq!(*a, vec![1, 2]);
    assert_eq!(*b, vec![1]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
