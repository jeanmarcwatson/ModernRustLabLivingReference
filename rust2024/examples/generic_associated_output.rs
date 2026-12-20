//! Lab RUST-315
//! Use an associated output type in a generic function.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! An associated output type lets a generic function return the type selected
//! by the implementation rather than introducing a separate unconstrained type
//! parameter.

fn main() {
    fn combine<T: std::ops::Add>(a: T, b: T) -> T::Output {
        a + b
    }
    // Check the observed result against the expected value 5.
    assert_eq!(combine(2, 3), 5);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
