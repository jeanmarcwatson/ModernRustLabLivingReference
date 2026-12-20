//! Lab RUST-157
//! Replace a value through shared access.
//! Feature introduction: Rust 1.17 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Cell::replace exchanges the stored value through a shared reference without
//! exposing a reference to its interior.

fn main() {
    let cell = std::cell::Cell::new(3);
    // Check the observed result against the expected value 3.
    assert_eq!(cell.replace(9), 3);
    // Check the observed result against the expected value 9.
    assert_eq!(cell.get(), 9);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
