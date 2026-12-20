//! Lab RUST-287
//! Accept a type fragment.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A ty fragment captures a type syntax fragment, allowing expansion to use it
//! in a type position.

fn main() {
    macro_rules! zero {
        ($t:ty) => {
            <$t>::default()
        };
    }
    // Check the observed result against the expected value 0.
    assert_eq!(zero!(u32), 0);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
