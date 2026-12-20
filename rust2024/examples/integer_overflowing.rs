//! Lab RUST-179
//! Return both the result and overflow flag.
//! Feature introduction: Rust 1.7 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Overflowing arithmetic returns the wrapped result and a flag indicating
//! whether the mathematical result exceeded the type range.

fn main() {
    fn add(a: u8, b: u8) -> (u8, bool) {
        a.overflowing_add(b)
    }
    assert_eq!(add(255, 1), (0, true));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
