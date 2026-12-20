//! Lab RUST-279
//! Wait for a condition under a mutex.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A condition variable releases the mutex while waiting and reacquires it
//! before returning. Recheck the predicate because wakeups may be spurious.

fn main() {
    use std::sync::{Condvar, Mutex};
    let x = Mutex::new(false);
    let c = Condvar::new();
    std::thread::scope(|s| {
        s.spawn(|| {
            // Extracts the value or panics with context; use recoverable error handling for
            // failures callers can reasonably handle.
            *x.lock().expect("lock") = true;
            c.notify_one();
        });
        let guard = c
            .wait_while(x.lock().expect("lock"), |ready| !*ready)
            .expect("wait");
        assert!(*guard);
    });
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
