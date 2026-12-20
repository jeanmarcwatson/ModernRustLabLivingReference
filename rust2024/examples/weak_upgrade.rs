//! Lab RUST-269
//! Observe whether shared ownership still exists.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Weak does not keep the payload alive. upgrade returns Some strong owner
//! while the payload exists and None after the last strong owner drops.

fn main() {
    use std::rc::Rc;
    let x = Rc::new(7);
    let w = Rc::downgrade(&x);
    assert_eq!(w.upgrade().as_deref(), Some(&7));
    drop(x);
    // Attempts to obtain a strong reference; None indicates that the referenced value has already
    // been dropped.
    assert!(w.upgrade().is_none());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
