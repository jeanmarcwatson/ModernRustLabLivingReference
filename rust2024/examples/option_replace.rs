//! Lab RUST-108
//! Replace a value and recover its predecessor.
//! Feature introduction: Rust 1.31 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! replace installs Some(new) and returns the previous option, transferring
//! ownership of the old payload without cloning.

fn main() {
    let mut slot = Some(4);
    assert_eq!(slot.replace(8), Some(4));
    assert_eq!(slot, Some(8));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
