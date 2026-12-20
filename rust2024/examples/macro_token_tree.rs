//! Lab RUST-288
//! Stringify arbitrary token trees.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! stringify converts source tokens to text at compile time rather than
//! evaluating their expressions; exact formatting is not a stable serialization
//! format.

fn main() {
    macro_rules! tokens { ($($t:tt)*) => { stringify!($($t)*) }; }
    // Check the observed result against the expected value "alpha + beta".
    assert_eq!(tokens!(alpha + beta), "alpha + beta");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
