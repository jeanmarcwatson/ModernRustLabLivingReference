//! Lab RUST-275
//! Detect a full bounded channel.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! try_send reports a full or disconnected channel without blocking and returns
//! ownership of the unsent message on failure.

fn main() {
    use std::sync::mpsc::{TrySendError, sync_channel};
    let (tx, rx) = sync_channel(1);
    // Extracts the value or panics with context; use recoverable error handling for failures
    // callers can reasonably handle.
    tx.send(1).expect("send");
    assert_eq!(tx.try_send(2), Err(TrySendError::Full(2)));
    // Check the observed result against the expected value 1.
    assert_eq!(rx.recv().expect("receive"), 1);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
