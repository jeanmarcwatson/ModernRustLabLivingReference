//! Lab RUST-082
//! Domain errors can be represented as enums.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A custom error enum models domain-specific failure in a Result. Deriving
//! Debug and PartialEq supports testing; production errors often also implement
//! Display and Error.

fn main() {
    #[derive(Debug, PartialEq)]
    enum Error {
        Negative,
    }
    fn validate(n: i32) -> Result<i32, Error> {
        if n < 0 {
            // Return a typed validation failure rather than a magic numeric sentinel.
            Err(Error::Negative)
        } else {
            Ok(n)
        }
    }
    assert_eq!(validate(-1), Err(Error::Negative));
    assert_eq!(validate(2), Ok(2));
    assert_eq!(validate(0), Ok(0));
}

#[test]
fn verify() {
    main();
}
