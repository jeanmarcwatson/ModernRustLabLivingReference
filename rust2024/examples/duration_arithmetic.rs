//! Lab RUST-168
//! Add time durations without sleeping.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Duration represents a nonnegative time span; arithmetic operates on values
//! without sleeping or measuring wall-clock time.

fn main() {
    let a = std::time::Duration::from_millis(250);
    let b = std::time::Duration::from_millis(750);
    assert_eq!(a + b, std::time::Duration::from_secs(1));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
