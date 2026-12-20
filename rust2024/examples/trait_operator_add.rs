//! Lab RUST-307
//! Implement addition for a domain type.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Implementing Add defines the behavior of + for the domain type; its
//! associated Output need not be Self.

fn main() {
    use std::ops::Add;
    struct Distance(u32);
    impl Add for Distance {
        type Output = Self;
        fn add(self, rhs: Self) -> Self {
            Self(self.0 + rhs.0)
        }
    }
    // Check the observed result against the expected value 5.
    assert_eq!((Distance(2) + Distance(3)).0, 5);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
