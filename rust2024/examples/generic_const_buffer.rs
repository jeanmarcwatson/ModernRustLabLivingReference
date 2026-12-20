//! Lab RUST-258
//! Encode buffer capacity in a type.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Const generic dimensions form part of the type, enabling compile-time shape
//! checking without runtime size metadata.

fn main() {
    struct Buffer<const N: usize>([u8; N]);
    impl<const N: usize> Buffer<N> {
        fn capacity(&self) -> usize {
            self.0.len()
        }
    }
    let x = Buffer([0; 8]);
    // Check the observed result against the expected value 8.
    assert_eq!(x.capacity(), 8);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
