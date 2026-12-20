//! Lab RUST-140
//! Construct an array from indices.
//! Feature introduction: Rust 1.63 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! from_fn constructs each array element using its index, allowing non-Copy
//! values without cloning a seed.

fn main() {
    let data: [usize; 4] = std::array::from_fn(|i| i * i);
    assert_eq!(data, [0, 1, 4, 9]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
