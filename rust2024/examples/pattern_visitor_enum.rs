//! Lab RUST-393
//! Process variant-specific data through exhaustive matching.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Matching an enum visits variant-specific data with exhaustive compile-time
//! checking, suitable for a closed set of variants.

fn main() {
    enum Shape {
        Square(u32),
        Rectangle(u32, u32),
    }
    fn area(s: Shape) -> u32 {
        match s {
            Shape::Square(a) => a * a,
            Shape::Rectangle(a, b) => a * b,
        }
    }
    // Check the observed result against the expected value 9.
    assert_eq!(area(Shape::Square(3)), 9);
    // Check the observed result against the expected value 8.
    assert_eq!(area(Shape::Rectangle(2, 4)), 8);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
