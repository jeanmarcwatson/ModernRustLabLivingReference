//! Lab RUST-253
//! Implement a trait for different input types.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A generic trait parameter permits different implementations for different
//! input types, unlike a single associated type selected by an implementation.

fn main() {
    trait Convert<T> {
        fn convert(&self, x: T) -> i32;
    }
    struct Adapter;
    impl Convert<bool> for Adapter {
        fn convert(&self, x: bool) -> i32 {
            i32::from(x)
        }
    }
    impl Convert<i16> for Adapter {
        fn convert(&self, x: i16) -> i32 {
            i32::from(x)
        }
    }
    // Check the observed result against the expected value 1.
    assert_eq!(Adapter.convert(true), 1);
    // Check the observed result against the expected value 7.
    assert_eq!(Adapter.convert(7_i16), 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
