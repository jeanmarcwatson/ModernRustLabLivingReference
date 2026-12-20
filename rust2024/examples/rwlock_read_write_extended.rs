//! Lab RUST-276
//! Separate shared reads from exclusive writes.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! RwLock permits concurrent shared readers or one exclusive writer. Guards
//! delimit access and release the lock on drop.

fn main() {
    let x = std::sync::RwLock::new(1);
    {
        // Extracts the value or panics with context; use recoverable error handling for failures
        // callers can reasonably handle.
        let mut w = x.write().expect("write");
        *w += 2;
    }
    let a = x.read().expect("read");
    let b = x.read().expect("read");
    assert_eq!((*a, *b), (3, 3));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
