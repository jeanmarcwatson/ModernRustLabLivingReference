//! Lab RUST-134
//! Search sorted data.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! binary_search requires sorted input and returns either a matching index or
//! an insertion position; duplicate matches need not be the first.

fn main() {
    let data = [2, 4, 8];
    assert_eq!(data.binary_search(&4), Ok(1));
    assert_eq!(data.binary_search(&5), Err(2));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
