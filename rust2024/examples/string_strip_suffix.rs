//! Lab RUST-149
//! Remove a known suffix.
//! Feature introduction: Rust 1.45 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! strip_suffix returns a borrowed prefix if the suffix matches, otherwise
//! None.

fn main() {
    let text = "report.txt";
    assert_eq!(text.strip_suffix(".txt"), Some("report"));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
