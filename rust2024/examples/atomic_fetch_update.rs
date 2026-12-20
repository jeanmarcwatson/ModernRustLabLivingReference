//! Lab RUST-278
//! Conditionally update an atomic value using the historical and modern APIs.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! The update closure can be retried under contention and must not rely on
//! running exactly once. Returning None declines the update; the historical
//! fetch_update name is deprecated on the tested compiler.

use std::sync::atomic::{AtomicUsize, Ordering};

// Retain the historical API deliberately for this living reference.
#[allow(deprecated)]
fn historical_update(x: &AtomicUsize) -> Result<usize, usize> {
    // Returns None on overflow rather than wrapping or panicking.
    x.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1))
}

fn main() {
    let x = AtomicUsize::new(2);
    assert_eq!(historical_update(&x), Ok(2));
    // Check the observed result against the expected value 3.
    assert_eq!(x.load(Ordering::Relaxed), 3);

    // Modern replacement for fetch_update.
    assert_eq!(
        x.try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1)),
        Ok(3)
    );
    // Check the observed result against the expected value 4.
    assert_eq!(x.load(Ordering::Relaxed), 4);

    let max = AtomicUsize::new(usize::MAX);
    assert_eq!(
        max.try_update(Ordering::Relaxed, Ordering::Relaxed, |v| v.checked_add(1)),
        Err(usize::MAX)
    );
    // Check the observed result against the expected value usize::MAX.
    assert_eq!(max.load(Ordering::Relaxed), usize::MAX);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
