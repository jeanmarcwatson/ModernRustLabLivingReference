//! Lab RUST-341
//! Preserve original positions while filtering.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Enumerating before filtering preserves original positions; reversing the
//! adapter order would number only retained items.

fn main() {
    let a = [3, 4, 5, 6];
    let positions: Vec<_> = a
        .iter()
        .enumerate()
        .filter_map(|(i, n)| (n % 2 == 0).then_some(i))
        .collect();
    assert_eq!(positions, [1, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
