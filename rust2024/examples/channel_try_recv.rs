//! Lab RUST-274
//! Distinguish empty and disconnected channels.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! try_recv distinguishes an empty connected channel from a disconnected one
//! without blocking.

fn main() {
    use std::sync::mpsc::{TryRecvError, channel};
    let (tx, rx) = channel::<i32>();
    assert_eq!(rx.try_recv(), Err(TryRecvError::Empty));
    drop(tx);
    assert_eq!(rx.try_recv(), Err(TryRecvError::Disconnected));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
