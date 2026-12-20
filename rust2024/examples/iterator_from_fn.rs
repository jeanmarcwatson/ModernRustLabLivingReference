//! Lab RUST-214
//! Generate values from mutable state.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A closure supplies values lazily. from_fn can terminate with None;
//! repeat_with produces an unbounded sequence unless limited.

fn main() {
    let mut n = 0;
    let x: Vec<_> = std::iter::from_fn(|| {
        n += 1;
        (n <= 3).then_some(n)
    })
    .collect();
    assert_eq!(x, vec![1, 2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
