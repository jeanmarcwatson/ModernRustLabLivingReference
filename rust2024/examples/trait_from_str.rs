//! Lab RUST-309
//! Parse a domain type using FromStr.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! FromStr defines fallible text parsing with an associated error type; parse
//! delegates to this implementation.

fn main() {
    use std::str::FromStr;
    struct Port(u16);
    impl FromStr for Port {
        type Err = std::num::ParseIntError;
        fn from_str(s: &str) -> Result<Self, Self::Err> {
            // Transforms successful/present values or iterator items without requiring an explicit
            // loop; the receiver determines the semantics.
            s.parse().map(Self)
        }
    }
    assert_eq!("80".parse::<Port>().map(|p| p.0), Ok(80));
    assert!("bad".parse::<Port>().is_err());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
