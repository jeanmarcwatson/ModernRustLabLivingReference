//! Lab RUST-102
//! Combine two optional values.
//! Feature introduction: Rust 1.46 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! zip returns Some of a pair only when both inputs are Some. It consumes both
//! options; use as_ref first if the original owners must remain available.

fn main() {
    let a = Some(3);
    let b = Some(4);
    assert_eq!(a.zip(b), Some((3, 4)));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
