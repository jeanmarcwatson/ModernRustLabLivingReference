//! Lab RUST-265
//! Mutate only uniquely owned shared data.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Rc::get_mut returns exclusive access only when no other strong or weak
//! references exist.

fn main() {
    use std::rc::Rc;
    let mut a = Rc::new(1);
    let b = Rc::clone(&a);
    assert!(Rc::get_mut(&mut a).is_none());
    drop(b);
    // Extracts the value or panics with context; use recoverable error handling for failures
    // callers can reasonably handle.
    *Rc::get_mut(&mut a).expect("unique") = 2;
    // Check the observed result against the expected value 2.
    assert_eq!(*a, 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
