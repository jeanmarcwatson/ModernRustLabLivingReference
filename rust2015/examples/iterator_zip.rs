//! Lab RUST-070
//! Zip stops at the shorter input.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! zip pairs successive items from two iterators and stops when either is
//! exhausted. It does not require equal lengths or pad missing values.

fn main() {
    // Pair three left-side candidates with only two right-side candidates.
    let pairs: Vec<_> = (1..4).zip(4..6).collect();
    assert_eq!(pairs, vec![(1, 4), (2, 5)]);
}

#[test]
fn verify() {
    main();
}
