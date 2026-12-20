//! Lab RUST-316
//! Clone shared storage on mutation.
//! Edition 2024; historical feature baseline not yet verified.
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
    assert_eq!(*b, [1]);
    assert_eq!(*a, [1, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
