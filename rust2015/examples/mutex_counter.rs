//! Lab RUST-090
//! Mutex protects shared mutable state.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Mutex protects data through an exclusive lock guard; dropping the guard
//! unlocks it. Arc lets multiple threads own the mutex. unwrap assumes the lock
//! has not been poisoned.

fn main() {
    use std::sync::{Arc, Mutex};
    let count = Arc::new(Mutex::new(0));
    let worker_count = Arc::clone(&count);
    std::thread::spawn(move || {
        // Acquire the lock and mutate the protected counter through its guard.
        *worker_count.lock().unwrap() += 1;
    })
    .join()
    .unwrap();
    assert_eq!(*count.lock().unwrap(), 1);
}

#[test]
fn verify() {
    main();
}
