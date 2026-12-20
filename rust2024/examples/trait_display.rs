//! Lab RUST-308
//! Implement user-facing formatting.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Display defines user-facing formatting through a Formatter and returns
//! fmt::Result rather than allocating a String itself.

fn main() {
    use std::fmt;
    struct Port(u16);
    impl fmt::Display for Port {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "port:{}", self.0)
        }
    }
    // Check the observed result against the expected value "port:80".
    assert_eq!(Port(80).to_string(), "port:80");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
