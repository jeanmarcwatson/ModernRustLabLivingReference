//! Lab RUST-392
//! Enforce an invariant at construction.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A newtype is a distinct nominal type even when it wraps a primitive. Private
//! fields and checked constructors can enforce domain invariants.

fn main() {
    struct Percent(u8);
    impl Percent {
        fn new(n: u8) -> Option<Self> {
            (n <= 100).then_some(Self(n))
        }
    }
    assert_eq!(Percent::new(50).map(|p| p.0), Some(50));
    assert!(Percent::new(101).is_none());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
