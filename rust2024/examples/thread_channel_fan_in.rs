//! Lab RUST-328
//! Combine messages from multiple producers.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Cloned senders let multiple producers feed one receiver. Cross-producer
//! arrival order is not guaranteed; drop all senders to terminate reception.

fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|s| {
        for n in 1..=3 {
            // Explicitly requests duplication according to the type’s Clone implementation;
            // cloning a smart pointer may share rather than duplicate its allocation.
            let tx = tx.clone();
            // Extracts a successful or present value; panics on Err or None. Here the fixture is
            // expected to succeed; production inputs need deliberate error handling.
            s.spawn(move || tx.send(n).unwrap());
        }
    });
    drop(tx);
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let mut values: Vec<_> = rx.into_iter().collect();
    values.sort_unstable();
    assert_eq!(values, [1, 2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
