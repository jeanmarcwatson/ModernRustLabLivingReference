//! Lab RUST-123
//! Replace a range with new values.
//! Feature introduction: Rust 1.21 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! splice replaces a range with an iterator of new elements and yields removed
//! elements. Replacement length may differ from the removed range.

fn main() {
    let mut values = vec![1, 2, 3];
    drop(values.splice(1..2, [7, 8]));
    assert_eq!(values, [1, 7, 8, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
