//! Lab RUST-009
//! Propagate errors with the question-mark operator.
//! Feature baseline: Rust 1.13; edition 2018.
//!
//! ## Concept and practical context
//! The question-mark operator extracts Ok or returns early on Err, converting
//! the error when required. It does not catch panics. Useful for parsing
//! pipelines without nested matches.

fn main() {
    fn parse(s: &str) -> Result<i32, std::num::ParseIntError> {
        // On parse failure, return the ParseIntError to the caller immediately.
        let n = s.parse::<i32>()?;
        Ok(n)
    }
    assert_eq!(parse("42").unwrap(), 42);
    assert!(parse("bad").is_err());
}

#[test]
fn verify() {
    main();
}
