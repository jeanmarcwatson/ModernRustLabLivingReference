//! Lab RUST-178
//! Explicitly wrap arithmetic at the numeric limit.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Wrapping arithmetic explicitly computes modulo the integer width,
//! independent of debug overflow checks.

fn main() {
    fn add(a: u8, b: u8) -> u8 {
        a.wrapping_add(b)
    }
    // Check the observed result against the expected value 0.
    assert_eq!(add(255, 1), 0);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
