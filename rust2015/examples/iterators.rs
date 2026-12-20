//! Lab RUST-006
//! Compose lazy iterator adapters.
//! Feature baseline: Rust 1.11; edition 2015.
//!
//! ## Concept and practical context
//! Iterator adapters filter and map lazily; sum consumes the pipeline. iter
//! borrows array elements, so filter receives a reference to the yielded
//! reference. Comparable to C++ ranges views followed by a reduction.

fn main() {
    let values = [1, 2, 3, 4];
    // Keep even values, square them, and sum 4 + 16 without an intermediate vector.
    let total: i32 = values.iter().filter(|&&n| n % 2 == 0).map(|&n| n * n).sum();
    assert_eq!(total, 20);
}

#[test]
fn verify() {
    main();
}
