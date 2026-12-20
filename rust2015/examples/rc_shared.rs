//! Lab RUST-084
//! Rc tracks shared ownership on one thread.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Rc provides non-atomic reference-counted shared ownership for one thread.
//! Rc::clone increments the strong count rather than cloning the inner value.
//! Compare shared_ptr, but Rc is not thread-safe.

fn main() {
    use std::rc::Rc;
    let a = Rc::new(42);
    // Create a second owner of the same allocation.
    let b = Rc::clone(&a);
    assert_eq!(Rc::strong_count(&a), 2);
    assert_eq!(*b, 42);
}

#[test]
fn verify() {
    main();
}
