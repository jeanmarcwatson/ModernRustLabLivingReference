//! Lab RUST-351
//! Define a domain error implementing Error.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A domain error implementing Display and Error integrates with standard error
//! reporting while retaining a concrete type for matching.

fn main() {
    #[derive(Debug)]
    struct Invalid;
    impl std::fmt::Display for Invalid {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("invalid")
        }
    }
    impl std::error::Error for Invalid {}
    let e: Box<dyn std::error::Error> = Box::new(Invalid);
    // Check the observed result against the expected value "invalid".
    assert_eq!(e.to_string(), "invalid");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
