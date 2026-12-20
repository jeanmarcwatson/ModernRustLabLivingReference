//! Lab RUST-239
//! Borrow every array element.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! each_ref produces an array of shared references with the same length,
//! without moving the original elements.

fn main() {
    let x = [String::from("a"), String::from("b")];
    let refs = x.each_ref();
    assert_eq!(refs.map(String::as_str), ["a", "b"]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
