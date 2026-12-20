//! Lab RUST-007
//! Represent recoverable failure explicitly.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Result distinguishes success from failure in the return type. checked_div
//! also handles signed overflow; zero is classified separately. Unlike throwing
//! C++ exceptions, callers receive an explicit value.

fn main() {
    fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
        if b == 0 {
            Err("zero divisor")
        } else {
            // Convert the optional checked quotient into a Result with an overflow
            // reason.
            a.checked_div(b).ok_or("overflow")
        }
    }
    assert_eq!(divide(12, 3), Ok(4));
    assert_eq!(divide(1, 0), Err("zero divisor"));
}

#[test]
fn verify() {
    main();
}
