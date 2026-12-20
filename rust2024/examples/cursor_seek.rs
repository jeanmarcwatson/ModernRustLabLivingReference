//! Lab RUST-170
//! Reposition an in-memory stream.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Seek changes the cursor position without modifying the underlying bytes;
//! subsequent reads start at the new position.

fn main() {
    use std::io::{Seek, SeekFrom};
    let mut cursor = std::io::Cursor::new(b"abc");
    // Check the observed result against the expected value 2.
    assert_eq!(cursor.seek(SeekFrom::Start(2)).unwrap(), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
