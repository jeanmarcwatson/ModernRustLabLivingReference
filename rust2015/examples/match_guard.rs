//! Lab RUST-046
//! A guard adds a condition to a pattern.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A match guard adds a boolean condition after a pattern matches. Guards do
//! not count as exhaustive coverage, so an unguarded fallback remains
//! necessary.

fn main() {
    fn classify(n: i32) -> i32 {
        match n {
            // Bind the candidate and accept this arm only for negative values.
            x if x < 0 => -1,
            0 => 0,
            _ => 1,
        }
    }
    assert_eq!(classify(-5), -1);
    assert_eq!(classify(0), 0);
    assert_eq!(classify(4), 1);
}

#[test]
fn verify() {
    main();
}
