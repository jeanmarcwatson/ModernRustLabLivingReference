//! Lab RUST-266
//! Detect a conflicting borrow without panicking.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! RefCell enforces shared-versus-exclusive borrowing at runtime. try_borrow
//! and try_borrow_mut report conflicts instead of panicking.

fn main() {
    let x = std::cell::RefCell::new(1);
    // Checks exclusive borrowing dynamically; overlapping incompatible RefCell borrows panic.
    let guard = x.borrow_mut();
    assert!(x.try_borrow().is_err());
    drop(guard);
    // Check the observed result against the expected value 1.
    assert_eq!(*x.borrow(), 1);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
