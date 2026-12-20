//! Lab RUST-252
//! Associate a constant with a type.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! An associated constant belongs to an implementation and can be accessed
//! through the implementing type or a generic trait bound.

fn main() {
    trait Limit {
        const MAX: usize;
    }
    struct Small;
    impl Limit for Small {
        const MAX: usize = 8;
    }
    fn limit<T: Limit>() -> usize {
        T::MAX
    }
    // Check the observed result against the expected value 8.
    assert_eq!(limit::<Small>(), 8);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
