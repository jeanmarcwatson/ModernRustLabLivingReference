//! Lab RUST-215
//! Separate paired values.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! unzip consumes pairs and collects each component into its own collection,
//! preserving traversal order.

fn main() {
    // Converts the receiver into an iterator; owned collections generally transfer their elements,
    // while references yield borrows.
    let (a, b): (Vec<_>, Vec<_>) = [(1, 'a'), (2, 'b')].into_iter().unzip();
    assert_eq!(a, vec![1, 2]);
    assert_eq!(b, vec!['a', 'b']);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
