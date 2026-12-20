//! Lab RUST-327
//! Recover a value after a thread panics holding a mutex.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A panic while holding a mutex may poison it. Recovering the guard is
//! possible, but the caller must check whether protected invariants still hold.

fn main() {
    use std::sync::Mutex;
    let lock = Mutex::new(7);
    std::thread::scope(|s| {
        let worker = s.spawn(|| {
            // Extracts a successful or present value; panics on Err or None. Here the fixture is
            // expected to succeed; production inputs need deliberate error handling.
            let _guard = lock.lock().unwrap();
            panic!("intentional");
        });
        // For a thread handle, waits for completion and returns its result, including a possible
        // panic.
        assert!(worker.join().is_err());
    });
    assert!(lock.is_poisoned());
    // Acquires exclusive access through a guard; dropping the guard releases the mutex. Poisoning
    // must be considered.
    let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    // Check the observed result against the expected value 7.
    assert_eq!(*guard, 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
