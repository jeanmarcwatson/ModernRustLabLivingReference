//! Lab RUST-349
//! Generate values lazily with a closure.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A closure supplies values lazily. from_fn can terminate with None;
//! repeat_with produces an unbounded sequence unless limited.

fn main() {
    let mut n = 0;
    let values: Vec<_> = std::iter::repeat_with(|| {
        n += 2;
        n
    })
    .take(3)
    .collect();
    assert_eq!(values, [2, 4, 6]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
