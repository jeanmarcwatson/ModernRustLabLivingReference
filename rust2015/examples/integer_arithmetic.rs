//! Lab RUST-019
//! Integer division truncates toward zero.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Signed integer division truncates toward zero; remainder has the dividend's
//! sign when nonzero. Division by zero and MIN / -1 are invalid. This matches
//! modern C++ quotient and remainder rules for representable results.

fn quotient_and_remainder(dividend: i32, divisor: i32) -> (i32, i32) {
    // Compute quotient and remainder using the same operands.
    (dividend / divisor, dividend % divisor)
}

fn main() {
    assert_eq!(quotient_and_remainder(7, 3), (2, 1));
    assert_eq!(quotient_and_remainder(-7, 3), (-2, -1));
    assert_eq!(quotient_and_remainder(7, -3), (-2, 1));
    assert_eq!(quotient_and_remainder(-7, -3), (2, -1));
    assert_eq!(quotient_and_remainder(6, 3), (2, 0));
}

#[test]
fn verify() {
    main();
}
