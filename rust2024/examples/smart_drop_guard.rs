//! Lab RUST-319
//! Run cleanup through RAII.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Drop runs when an initialized owner leaves scope, including ordinary
//! unwinding. It is not guaranteed on process abort or deliberate leaks.

fn main() {
    use std::cell::Cell;
    struct Guard<'a>(&'a Cell<bool>);
    impl Drop for Guard<'_> {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let done = Cell::new(false);
    {
        let _guard = Guard(&done);
        // Uses the receiver’s checked lookup interface rather than assuming an index or key
        // exists.
        assert!(!done.get());
    }
    assert!(done.get());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
