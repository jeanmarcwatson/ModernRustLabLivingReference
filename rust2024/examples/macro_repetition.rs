//! Lab RUST-190
//! Expand repeated expressions into an array.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Macro repetitions expand captured syntax at compile time. Separators and
//! nesting must match the repetition structure in the matcher.

fn main() {
    macro_rules! squares { ($($n:expr),+) => { [$($n * $n),+] }; }
    assert_eq!(squares!(2, 3, 4), [4, 9, 16]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
