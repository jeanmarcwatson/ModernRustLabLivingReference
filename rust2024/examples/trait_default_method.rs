//! Lab RUST-306
//! Provide a reusable default trait method.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A default trait method supplies reusable behavior and may call required
//! methods implemented by each concrete type.

fn main() {
    trait Measure {
        fn width(&self) -> u32;
        fn doubled(&self) -> u32 {
            self.width() * 2
        }
    }
    struct Item(u32);
    impl Measure for Item {
        fn width(&self) -> u32 {
            self.0
        }
    }
    // Check the observed result against the expected value 6.
    assert_eq!(Item(3).doubled(), 6);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
