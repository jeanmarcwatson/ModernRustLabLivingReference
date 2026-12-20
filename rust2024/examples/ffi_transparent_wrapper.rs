//! Lab RUST-375
//! Use a transparent wrapper with underlying layout.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! repr(transparent) gives a wrapper the layout and ABI of its single
//! nontrivial field, subject to the representation restrictions.

fn main() {
    #[repr(transparent)]
    struct Handle(u64);
    assert_eq!(std::mem::size_of::<Handle>(), std::mem::size_of::<u64>());
    // Check the observed result against the expected value 7.
    assert_eq!(Handle(7).0, 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
