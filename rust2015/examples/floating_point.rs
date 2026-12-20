//! Lab RUST-020
//! Floating point comparisons can use a tolerance.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Binary floating point cannot represent many decimal fractions exactly. An
//! absolute tolerance is appropriate for this small fixed-scale example;
//! general comparisons may require relative tolerance and special-value
//! handling.

fn main() {
    // Measure the rounding discrepancy instead of requiring exact equality.
    let error = (0.1_f64 + 0.2 - 0.3).abs();
    assert!(error < 1e-12);
}

#[test]
fn verify() {
    main();
}
