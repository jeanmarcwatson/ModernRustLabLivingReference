//! Lab RUST-177
//! Clamp arithmetic at the numeric limit.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Saturating arithmetic clamps results at the numeric limits instead of
//! wrapping or panicking.

fn main() {
    fn add(a: u8, b: u8) -> u8 {
        a.saturating_add(b)
    }
    // Check the observed result against the expected value 255.
    assert_eq!(add(250, 10), 255);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
