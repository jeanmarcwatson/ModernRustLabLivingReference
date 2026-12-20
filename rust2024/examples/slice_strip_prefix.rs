//! Lab RUST-137
//! Remove a matching slice prefix.
//! Feature introduction: Rust 1.45 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! strip_prefix returns a borrowed suffix only when the specified prefix
//! matches, without allocating.

fn main() {
    let data = [1, 2, 3];
    assert_eq!(data.strip_prefix(&[1, 2]), Some(&[3][..]));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
