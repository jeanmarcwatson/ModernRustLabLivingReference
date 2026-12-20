//! Lab RUST-323
//! Consume a channel until all senders disconnect.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Receiver iteration blocks for messages and ends when all senders disconnect
//! and the queue is drained.

fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        for n in 1..=3 {
            // Extracts a successful or present value; panics on Err or None. Here the fixture is
            // expected to succeed; production inputs need deliberate error handling.
            tx.send(n).unwrap();
        }
    });
    // Check the observed result against the expected value 6.
    assert_eq!(rx.iter().sum::<i32>(), 6);
    // For a thread handle, waits for completion and returns its result, including a possible
    // panic.
    worker.join().unwrap();
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
