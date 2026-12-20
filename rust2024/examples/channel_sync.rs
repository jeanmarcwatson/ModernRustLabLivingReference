//! Lab RUST-273
//! Use a bounded synchronous channel.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A synchronous channel has bounded buffering; send can block when capacity is
//! exhausted. Zero capacity requires a rendezvous.

fn main() {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    // Extracts the value or panics with context; use recoverable error handling for failures
    // callers can reasonably handle.
    tx.send(7).expect("send");
    // Check the observed result against the expected value 7.
    assert_eq!(rx.recv().expect("receive"), 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
