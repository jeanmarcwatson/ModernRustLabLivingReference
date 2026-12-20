//! Lab RUST-155
//! Recover uniquely owned shared data.
//! Feature introduction: Rust 1.4 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! try_unwrap recovers the owned payload only when exactly one strong owner
//! remains; failure returns the Arc.

fn main() {
    let a = std::sync::Arc::new(String::from("data"));
    // Check the observed result against the expected value "data".
    assert_eq!(std::sync::Arc::try_unwrap(a).unwrap(), "data");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
