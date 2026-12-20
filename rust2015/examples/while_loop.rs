//! Lab RUST-030
//! While repeats while a condition holds.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! while evaluates its condition before each iteration and may run zero times.
//! Integer division reduces this positive counter until the condition becomes
//! false.

fn main() {
    let mut n = 8;
    while n > 1 {
        // Halve the counter to make progress toward termination.
        n /= 2;
    }
    assert_eq!(n, 1);
}

#[test]
fn verify() {
    main();
}
