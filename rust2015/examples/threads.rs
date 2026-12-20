//! Lab RUST-008
//! Join a worker thread.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! spawn starts an OS thread and returns a JoinHandle. join waits for
//! completion and returns either the worker result or a panic payload.
//! Comparable to joining std::thread, but the result is carried by the handle.

fn main() {
    // The closure computes independently; join retrieves its returned value.
    let handle = std::thread::spawn(|| 6 * 7);
    assert_eq!(handle.join().unwrap(), 42);
}

#[test]
fn verify() {
    main();
}
