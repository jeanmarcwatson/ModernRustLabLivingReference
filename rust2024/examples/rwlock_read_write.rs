//! Lab RUST-161
//! Use shared readers and exclusive writers.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! RwLock permits concurrent shared readers or one exclusive writer. Guards
//! delimit access and release the lock on drop.

fn main() {
    let lock = std::sync::RwLock::new(1);
    {
        // Extracts a successful or present value; panics on Err or None. Here the fixture is
        // expected to succeed; production inputs need deliberate error handling.
        let mut guard = lock.write().unwrap();
        *guard += 1;
    }
    // Check the observed result against the expected value 2.
    assert_eq!(*lock.read().unwrap(), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
