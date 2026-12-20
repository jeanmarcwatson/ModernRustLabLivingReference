//! Lab RUST-238
//! Borrow disjoint mutable elements.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! get_disjoint_mut checks bounds and overlap before returning multiple mutable
//! references, enforcing exclusive access safely.

fn main() {
    let mut x = [1, 2, 3];
    // Extracts the value or panics with context; use recoverable error handling for failures
    // callers can reasonably handle.
    let [a, b] = x.get_disjoint_mut([0, 2]).expect("distinct indices");
    *a += 1;
    *b += 2;
    assert_eq!(x, [2, 2, 5]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
