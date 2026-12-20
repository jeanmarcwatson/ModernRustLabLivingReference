//! Lab RUST-277
//! Attempt a nonblocking lock.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! try_lock does not wait for a held mutex; it distinguishes contention from
//! poisoning. A successful guard unlocks on drop.

fn main() {
    let x = std::sync::Mutex::new(1);
    // Extracts the value or panics with context; use recoverable error handling for failures
    // callers can reasonably handle.
    let guard = x.lock().expect("lock");
    assert!(x.try_lock().is_err());
    drop(guard);
    assert!(x.try_lock().is_ok());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
