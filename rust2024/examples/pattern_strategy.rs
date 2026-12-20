//! Lab RUST-297
//! Inject behavior using a callable.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A callable parameter separates an algorithm from its policy. Generic closure
//! bounds allow static dispatch without requiring a virtual base class.

fn main() {
    fn price<F: Fn(u32) -> u32>(base: u32, strategy: F) -> u32 {
        strategy(base)
    }
    // Check the observed result against the expected value 90.
    assert_eq!(price(100, |v| v - 10), 90);
    // Check the observed result against the expected value 100.
    assert_eq!(price(100, |v| v), 100);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
