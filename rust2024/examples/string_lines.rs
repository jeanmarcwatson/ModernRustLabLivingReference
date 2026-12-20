//! Lab RUST-143
//! Iterate over logical lines.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! lines splits on LF or CRLF and omits the final empty segment caused by a
//! trailing line terminator.

fn main() {
    // Consumes the iterator and constructs the requested collection; the destination type
    // determines the FromIterator implementation.
    let lines: Vec<_> = "a\r\nb\n".lines().collect();
    assert_eq!(lines, ["a", "b"]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
