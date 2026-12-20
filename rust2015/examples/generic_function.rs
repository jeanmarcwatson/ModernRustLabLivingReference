//! Lab RUST-050
//! Generic functions use trait bounds.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A generic function with T: Ord requires a total ordering. It consumes both
//! inputs and returns one; floating-point types do not implement Ord because of
//! NaN.

fn main() {
    // Express the ordering requirement at the function boundary.
    fn largest<T: Ord>(a: T, b: T) -> T {
        if a > b {
            a
        } else {
            b
        }
    }
    assert_eq!(largest(2, 7), 7);
    assert_eq!(largest("a", "b"), "b");
}

#[test]
fn verify() {
    main();
}
