//! Lab RUST-087
//! RefCell enforces borrowing rules at runtime.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! RefCell enforces shared/exclusive borrowing at runtime. borrow_mut returns a
//! guard; overlapping incompatible borrows panic unless try_borrow variants are
//! used. Useful for single-threaded interior mutability.

fn main() {
    use std::cell::RefCell;
    let c = RefCell::new(vec![1]);
    // The temporary exclusive guard ends at the statement boundary.
    c.borrow_mut().push(2);
    assert_eq!(*c.borrow(), vec![1, 2]);
}

#[test]
fn verify() {
    main();
}
