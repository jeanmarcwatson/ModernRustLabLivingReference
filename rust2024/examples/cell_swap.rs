//! Lab RUST-267
//! Exchange values through shared references.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Cell::swap exchanges interior values through shared references; Cell is not
//! Sync.

fn main() {
    use std::cell::Cell;
    let a = Cell::new(1);
    let b = Cell::new(2);
    a.swap(&b);
    assert_eq!((a.get(), b.get()), (2, 1));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
