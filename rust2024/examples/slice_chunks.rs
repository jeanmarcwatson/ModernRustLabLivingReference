//! Lab RUST-132
//! Partition into nonoverlapping chunks.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! chunks yields nonoverlapping borrowed slices; the final chunk can be shorter
//! than the requested nonzero size.

fn main() {
    let data = [1, 2, 3];
    assert_eq!(data.chunks(2).collect::<Vec<_>>(), [&[1, 2][..], &[3][..]]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
