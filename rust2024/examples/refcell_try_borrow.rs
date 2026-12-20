//! Lab RUST-156
//! Detect conflicting runtime borrows.
//! Feature introduction: Rust 1.13 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! RefCell enforces shared-versus-exclusive borrowing at runtime. try_borrow
//! and try_borrow_mut report conflicts instead of panicking.

fn main() {
    let cell = std::cell::RefCell::new(4);
    // Checks exclusive borrowing dynamically; overlapping incompatible RefCell borrows panic.
    let guard = cell.borrow_mut();
    assert!(cell.try_borrow().is_err());
    drop(guard);
    // Check the observed result against the expected value 4.
    assert_eq!(*cell.borrow(), 4);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
