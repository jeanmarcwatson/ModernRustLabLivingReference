//! Lab RUST-077
//! Option map transforms only Some.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Option::map transforms Some(T) into Some(U) and leaves None unchanged. The
//! closure is not called for None. Useful for optional configuration
//! transformations.

fn main() {
    assert_eq!(Some(3).map(|n| n * 2), Some(6));
    // Absence remains absence rather than becoming a default value.
    assert_eq!(None::<i32>.map(|n| n * 2), None);
}

#[test]
fn verify() {
    main();
}
