//! Lab RUST-162
//! Use a bounded channel.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! A synchronous channel has bounded buffering; send can block when capacity is
//! exhausted. Zero capacity requires a rendezvous.

fn main() {
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    tx.send(7).unwrap();
    assert!(tx.try_send(8).is_err());
    // Check the observed result against the expected value 7.
    assert_eq!(rx.recv().unwrap(), 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
