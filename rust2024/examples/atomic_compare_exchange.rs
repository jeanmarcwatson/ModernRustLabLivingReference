//! Lab RUST-165
//! Perform conditional atomic replacement.
//! Feature introduction: Rust 1.10 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! compare_exchange conditionally replaces a value only when it matches the
//! expected value; failure reports the observed value. Ordering controls
//! synchronization, not the comparison itself.

fn main() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let value = AtomicUsize::new(1);
    assert_eq!(
        value.compare_exchange(1, 2, Ordering::SeqCst, Ordering::SeqCst),
        Ok(1)
    );
    // Check the observed result against the expected value 2.
    assert_eq!(value.load(Ordering::SeqCst), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
