//! Lab RUST-056
//! Implement Add for a domain type.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Operator overloading uses standard traits such as Add. Its associated Output
//! specifies the result type, and this implementation consumes both operands.
//! Compare C++ operator+ overloads.

fn main() {
    use std::ops::Add;
    #[derive(Debug, PartialEq)]
    struct Metres(i32);
    impl Add for Metres {
        // Choose Metres as the result, preserving the unit type.
        type Output = Self;
        fn add(self, rhs: Self) -> Self {
            Metres(self.0 + rhs.0)
        }
    }
    assert_eq!(Metres(2) + Metres(3), Metres(5));
}

#[test]
fn verify() {
    main();
}
