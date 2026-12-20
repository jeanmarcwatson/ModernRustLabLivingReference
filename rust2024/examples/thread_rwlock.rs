//! Lab RUST-324
//! Separate shared reads from exclusive writes.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! RwLock permits concurrent shared readers or one exclusive writer. Guards
//! delimit access and release the lock on drop.

fn main() {
    use std::sync::RwLock;
    let lock = RwLock::new(2);
    {
        // Extracts a successful or present value; panics on Err or None. Here the fixture is
        // expected to succeed; production inputs need deliberate error handling.
        let a = lock.read().unwrap();
        let b = lock.read().unwrap();
        // Check the observed result against the expected value *b.
        assert_eq!(*a, *b);
    }
    *lock.write().unwrap() = 3;
    // Check the observed result against the expected value 3.
    assert_eq!(*lock.read().unwrap(), 3);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
