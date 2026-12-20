//! Lab RUST-312
//! Represent matrix dimensions in types.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Const generic dimensions form part of the type, enabling compile-time shape
//! checking without runtime size metadata.

fn main() {
    fn diagonal<const N: usize>(m: [[i32; N]; N]) -> i32 {
        (0..N).map(|i| m[i][i]).sum()
    }
    // Check the observed result against the expected value 5.
    assert_eq!(diagonal([[1, 2], [3, 4]]), 5);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
