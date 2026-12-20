//! Lab RUST-255
//! Implement a capability for all displayable types.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A blanket implementation applies to every type satisfying its bounds.
//! Coherence rules prevent overlapping implementations.

fn main() {
    trait Describe {
        fn describe(&self) -> String;
    }
    impl<T: std::fmt::Display> Describe for T {
        fn describe(&self) -> String {
            format!("value={self}")
        }
    }
    // Check the observed result against the expected value "value=7".
    assert_eq!(7.describe(), "value=7");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
