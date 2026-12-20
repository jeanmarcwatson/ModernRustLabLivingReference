//! Lab RUST-095
//! Const generics parameterize array length.
//! Feature baseline: Rust 1.51; edition 2018.
//!
//! ## Concept and practical context
//! Const generics allow a compile-time value to parameterize a type or
//! function. N is inferred from the array length, comparable to a C++ non-type
//! template parameter.

fn main() {
    // Accept arrays of any inferred N without converting to a slice.
    fn length<const N: usize>(_: &[i32; N]) -> usize {
        N
    }
    assert_eq!(length(&[1, 2, 3]), 3);
    assert_eq!(length(&[1]), 1);
    assert_eq!(length(&[]), 0);
}

#[test]
fn verify() {
    main();
}
