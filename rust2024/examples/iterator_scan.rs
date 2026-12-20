//! Lab RUST-111
//! Maintain running state.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! scan carries mutable state between elements and can terminate by returning
//! None. Unlike fold, it produces intermediate outputs lazily.

fn main() {
    let sums: Vec<_> = (1..4)
        .scan(0, |state, n| {
            *state += n;
            Some(*state)
        })
        .collect();
    assert_eq!(sums, [1, 3, 6]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
