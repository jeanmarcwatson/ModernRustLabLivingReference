//! Lab RUST-160
//! Detect a held mutex without blocking.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! try_lock does not wait for a held mutex; it distinguishes contention from
//! poisoning. A successful guard unlocks on drop.

fn main() {
    let mutex = std::sync::Mutex::new(0);
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let guard = mutex.lock().unwrap();
    assert!(mutex.try_lock().is_err());
    drop(guard);
    assert!(mutex.try_lock().is_ok());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
