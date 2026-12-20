//! Lab RUST-387
//! Inject a strategy through a closure.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A callable parameter separates an algorithm from its policy. Generic closure
//! bounds allow static dispatch without requiring a virtual base class.

fn main() {
    fn apply(x: i32, strategy: impl Fn(i32) -> i32) -> i32 {
        strategy(x)
    }
    // Check the observed result against the expected value 6.
    assert_eq!(apply(3, |x| x * 2), 6);
    // Check the observed result against the expected value 4.
    assert_eq!(apply(3, |x| x + 1), 4);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
