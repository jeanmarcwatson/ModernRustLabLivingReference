//! Lab RUST-097
//! Black box is an optimization hint useful in benchmarks.
//! Feature baseline: Rust 1.66; edition 2021.
//!
//! ## Concept and practical context
//! black_box is a best-effort optimization barrier useful in benchmarks. It
//! returns its input and does not guarantee timing, security or complete
//! prevention of optimization.

fn main() {
    // Pass the input through the optimization barrier.
    let value = std::hint::black_box(42);
    assert_eq!(value, 42);
}

#[test]
fn verify() {
    main();
}
