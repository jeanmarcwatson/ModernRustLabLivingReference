//! Lab RUST-254
//! Disambiguate methods with qualified syntax.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Fully qualified syntax names both the trait and implementing type to resolve
//! otherwise ambiguous methods.

fn main() {
    trait A {
        fn value(&self) -> i32;
    }
    trait B {
        fn value(&self) -> i32;
    }
    struct X;
    impl A for X {
        fn value(&self) -> i32 {
            1
        }
    }
    impl B for X {
        fn value(&self) -> i32 {
            2
        }
    }
    // Check the observed result against the expected value 1.
    assert_eq!(A::value(&X), 1);
    // Check the observed result against the expected value 2.
    assert_eq!(<X as B>::value(&X), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
