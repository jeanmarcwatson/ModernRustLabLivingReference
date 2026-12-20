//! Lab RUST-344
//! Find the first successful conversion.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! find_map returns the first Some produced by a conversion and skips earlier
//! None results.

fn main() {
    let values = ["bad", "12", "13"];
    assert_eq!(values.iter().find_map(|s| s.parse::<i32>().ok()), Some(12));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
