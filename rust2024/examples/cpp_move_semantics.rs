//! Lab RUST-396
//! Compare ownership transfer with C++ move semantics.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Moving a non-Copy Rust value transfers ownership and makes the old binding
//! unusable until reinitialized, unlike the generally valid but unspecified
//! state of moved-from C++ library objects.

fn main() {
    fn consume(s: String) -> usize {
        s.len()
    }
    let text = String::from("abc");
    // Check the observed result against the expected value 3.
    assert_eq!(consume(text), 3);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
