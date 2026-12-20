//! Lab RUST-318
//! Detect conflicting dynamic borrows without panicking.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! RefCell enforces shared-versus-exclusive borrowing at runtime. try_borrow
//! and try_borrow_mut report conflicts instead of panicking.

fn main() {
    use std::cell::RefCell;
    let cell = RefCell::new(1);
    // Checks exclusive borrowing dynamically; overlapping incompatible RefCell borrows panic.
    let guard = cell.borrow_mut();
    assert!(cell.try_borrow().is_err());
    drop(guard);
    // Check the observed result against the expected value 1.
    assert_eq!(*cell.borrow(), 1);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
