//! Lab RUST-133
//! Separate full chunks from a remainder.
//! Feature introduction: Rust 1.31 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! chunks_exact yields only complete chunks and exposes the leftover suffix
//! through remainder.

fn verify_chunks(data: &[i32], size: usize, expected: &[&[i32]], remainder: &[i32]) {
    // Yields full chunks of the requested nonzero size; trailing elements are exposed separately
    // as the remainder.
    let chunks = data.chunks_exact(size);
    // Check the observed result against the expected value remainder.
    assert_eq!(chunks.remainder(), remainder);
    // Check the observed result against the expected value expected.
    assert_eq!(chunks.collect::<Vec<_>>(), expected);
}

fn main() {
    let data = [1, 2, 3, 4, 5];
    verify_chunks(&data, 2, &[&[1, 2], &[3, 4]], &[5]);
    verify_chunks(&data, 3, &[&[1, 2, 3]], &[4, 5]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
