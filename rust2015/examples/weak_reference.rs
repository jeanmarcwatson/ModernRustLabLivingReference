//! Lab RUST-085
//! Weak references do not keep the allocation alive.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Weak observes an Rc allocation without keeping its value alive. upgrade
//! returns Some(Rc) only while a strong owner exists. Useful for breaking
//! ownership cycles.

fn main() {
    use std::rc::Rc;
    let a = Rc::new(42);
    let weak = Rc::downgrade(&a);
    assert!(weak.upgrade().is_some());
    // Release the final strong owner before testing the weak handle.
    drop(a);
    assert!(weak.upgrade().is_none());
}

#[test]
fn verify() {
    main();
}
