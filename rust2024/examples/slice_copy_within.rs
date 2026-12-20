//! Lab RUST-139
//! Copy overlapping elements safely.
//! Feature introduction: Rust 1.37 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! copy_within copies a range within one slice and supports overlapping source
//! and destination, analogous to memmove for Copy elements.

fn main() {
    let mut data = [1, 2, 3, 4];
    data.copy_within(0..2, 2);
    assert_eq!(data, [1, 2, 1, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
