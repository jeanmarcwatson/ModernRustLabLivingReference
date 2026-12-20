//! Lab RUST-398
//! Transfer exclusive heap ownership.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Box<T> owns a heap allocation exclusively. Moving the box transfers
//! ownership without relocating the pointee, analogous to moving a C++
//! unique_ptr.

fn main() {
    let owner = Box::new(8);
    // Moving a Box transfers ownership without copying its allocation.
    let address = std::ptr::from_ref(owner.as_ref());
    let mut new_owner = owner;
    // Check the observed result against the expected value address.
    assert_eq!(std::ptr::from_ref(new_owner.as_ref()), address);
    *new_owner += 1;
    // Check the observed result against the expected value 9.
    assert_eq!(*new_owner, 9);
    // The original owner can no longer be used.
    // The allocation is released when new_owner is dropped.
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
