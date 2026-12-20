//! Lab RUST-224
//! Remove adjacent duplicate keys.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! dedup removes consecutive equivalent elements, not all duplicates throughout
//! an unsorted vector. The key variant compares derived keys.

fn main() {
    let mut x = vec![(1, 'a'), (1, 'b'), (2, 'c')];
    x.dedup_by_key(|v| v.0);
    assert_eq!(x, vec![(1, 'a'), (2, 'c')]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
