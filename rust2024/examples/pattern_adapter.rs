//! Lab RUST-299
//! Adapt an existing interface to a trait.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! An adapter wraps an existing implementation and translates its interface to
//! the trait expected by callers.

fn main() {
    trait ReadValue {
        fn read(&self) -> i32;
    }
    struct Legacy {
        value: i32,
    }
    struct Adapter(Legacy);
    impl ReadValue for Adapter {
        fn read(&self) -> i32 {
            self.0.value
        }
    }
    // Check the observed result against the expected value 7.
    assert_eq!(Adapter(Legacy { value: 7 }).read(), 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
