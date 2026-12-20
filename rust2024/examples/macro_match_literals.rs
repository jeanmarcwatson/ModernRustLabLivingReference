//! Lab RUST-361
//! Select macro rules using literal tokens.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Literal tokens in macro rules select expansions syntactically, not by
//! evaluating runtime values; rule order can affect matching.

fn main() {
    macro_rules! mode {
        (read) => {
            1
        };
        (write) => {
            2
        };
    }
    // Check the observed result against the expected value 1.
    assert_eq!(mode!(read), 1);
    // Check the observed result against the expected value 2.
    assert_eq!(mode!(write), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
