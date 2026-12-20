//! Lab RUST-031
//! A half-open range excludes its end.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! for consumes an IntoIterator; a half-open range yields successive integers
//! excluding the end. Unlike C++ index loops, iteration need not expose an
//! increment operation.

fn main() {
    let mut sum = 0;
    // Visit 1, 2 and 3; 4 is excluded.
    for n in 1..4 {
        sum += n;
    }
    assert_eq!(sum, 6);
}

#[test]
fn verify() {
    main();
}
