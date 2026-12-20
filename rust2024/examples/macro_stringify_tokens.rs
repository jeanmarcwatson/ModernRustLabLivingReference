//! Lab RUST-365
//! Convert source tokens to text.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! stringify converts source tokens to text at compile time rather than
//! evaluating their expressions; exact formatting is not a stable serialization
//! format.

fn main() {
    macro_rules! label {
        ($x:ident) => {
            stringify!($x)
        };
    }
    // Check the observed result against the expected value "temperature".
    assert_eq!(label!(temperature), "temperature");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
