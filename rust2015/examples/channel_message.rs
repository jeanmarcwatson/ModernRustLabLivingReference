//! Lab RUST-091
//! Channels transfer values between threads.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! An mpsc channel transfers messages from senders to one receiver. recv blocks
//! until a message arrives or the channel disconnects. Ownership of sent values
//! moves through the channel.

fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    // Move the sender into the worker and transmit the integer.
    let worker = std::thread::spawn(move || tx.send(42).unwrap());
    assert_eq!(rx.recv().unwrap(), 42);
    worker.join().unwrap();
}

#[test]
fn verify() {
    main();
}
