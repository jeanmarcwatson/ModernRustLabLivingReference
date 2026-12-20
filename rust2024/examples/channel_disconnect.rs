//! Lab RUST-163
//! Detect sender disconnection.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Receiving reports disconnection after all senders are dropped and buffered
//! messages have been consumed.

fn main() {
    let (tx, rx) = std::sync::mpsc::channel::<i32>();
    drop(tx);
    // Waits for a message or disconnection; it can block while a sender remains alive.
    assert!(rx.recv().is_err());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
