//! Lab RUST-115
//! Guarantee exhaustion remains permanent.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! fuse ensures that after the first None, subsequent next calls also return
//! None, even for an iterator that could otherwise resume.

fn main() {
    let mut items = (0..1).fuse();
    assert_eq!(items.next(), Some(0));
    // Check the observed result against the expected value None.
    assert_eq!(items.next(), None);
    // Check the observed result against the expected value None.
    assert_eq!(items.next(), None);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
