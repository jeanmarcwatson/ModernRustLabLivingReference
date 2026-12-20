//! Lab RUST-250
//! Format into an existing string.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! fmt::Write appends formatted text to a String without creating a separate
//! formatted String first.

fn main() {
    use std::fmt::Write;
    let mut x = String::from("value=");
    write!(&mut x, "{:04}", 7).expect("string write");
    // Check the observed result against the expected value "value=0007".
    assert_eq!(x, "value=0007");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
