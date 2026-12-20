//! Lab RUST-314
//! Accept dynamically sized values by reference.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! The ?Sized bound removes the implicit Sized requirement, allowing
//! dynamically sized referents such as str behind a reference.

fn main() {
    fn bytes<T: ?Sized>(x: &T) -> usize {
        std::mem::size_of_val(x)
    }
    // Check the observed result against the expected value 3.
    assert_eq!(bytes("abc"), 3);
    // Check the observed result against the expected value 2.
    assert_eq!(bytes(&[1u8, 2][..]), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
