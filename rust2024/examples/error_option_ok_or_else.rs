//! Lab RUST-353
//! Construct an error lazily.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! ok_or_else turns absence into an error, evaluating the error-producing
//! closure only for None.

fn main() {
    fn required(x: Option<i32>) -> Result<i32, String> {
        x.ok_or_else(|| String::from("missing"))
    }
    assert_eq!(required(Some(3)), Ok(3));
    assert_eq!(required(None), Err(String::from("missing")));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
