//! Lab RUST-171
//! Read lines through BufRead.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! BufRead::lines yields Result<String> values, strips line endings, and can
//! report I/O or UTF-8 errors.

fn main() {
    use std::io::BufRead;
    let cursor = std::io::Cursor::new(b"a\nb\n");
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let lines: Vec<_> = cursor.lines().collect::<Result<_, _>>().unwrap();
    assert_eq!(lines, ["a", "b"]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
