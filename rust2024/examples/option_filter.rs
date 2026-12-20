//! Lab RUST-106
//! Keep a value only when a predicate holds.
//! Feature introduction: Rust 1.27 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! filter preserves a present payload only when the predicate accepts a shared
//! borrow of it; None does not invoke the predicate.

fn main() {
    let value = Some(12);
    assert_eq!(value.filter(|n| *n > 10), Some(12));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
