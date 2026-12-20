//! Lab RUST-088
//! Drop runs when a value leaves scope.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Drop runs when an owned value is destroyed during normal scope exit or
//! unwinding. A guard can perform cleanup using RAII, like a C++ destructor.
//! Abort and deliberate leaks can bypass cleanup.

fn main() {
    use std::cell::Cell;
    struct Guard<'a>(&'a Cell<bool>);
    impl<'a> Drop for Guard<'a> {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let flag = Cell::new(false);
    {
        // Keep the guard alive until the enclosing block ends.
        let _guard = Guard(&flag);
        assert!(!flag.get());
    }
    assert!(flag.get());
}

#[test]
fn verify() {
    main();
}
