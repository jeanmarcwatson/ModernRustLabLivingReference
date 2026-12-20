//! Lab RUST-311
//! Express multiple generic bounds in a where clause.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A where clause expresses trait bounds separately from parameter
//! declarations, making multiple constraints easier to read.

fn main() {
    fn render<T>(value: T) -> String
    where
        T: std::fmt::Display + Copy,
    {
        format!("{value}:{value}")
    }
    // Check the observed result against the expected value "4:4".
    assert_eq!(render(4), "4:4");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
