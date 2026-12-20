//! Lab RUST-235
//! Remove a matching slice prefix.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! strip_prefix returns a borrowed suffix only when the specified prefix
//! matches, without allocating.

fn main() {
    let x = [1, 2, 3];
    assert_eq!(x.strip_prefix(&[1, 2]), Some(&[3][..]));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
