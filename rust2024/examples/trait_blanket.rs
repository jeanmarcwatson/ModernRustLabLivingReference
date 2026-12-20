//! Lab RUST-182
//! Implement a trait for every type satisfying a bound.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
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
            self.to_string()
        }
    }
    // Check the observed result against the expected value "42".
    assert_eq!(42.describe(), "42");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
