//! Lab RUST-148
//! Append formatted data through fmt::Write.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! fmt::Write appends formatted text to a String without creating a separate
//! formatted String first.

fn main() {
    use std::fmt::Write;
    let mut text = String::new();
    write!(&mut text, "{:04}", 7).unwrap();
    // Check the observed result against the expected value "0007".
    assert_eq!(text, "0007");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
