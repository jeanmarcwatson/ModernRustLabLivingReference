//! Lab RUST-366
//! Read an in-bounds raw pointer offset.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Raw pointer reads require a live, aligned, initialized location valid for
//! the access. Pointer arithmetic must respect allocation bounds; unsafe does
//! not relax these obligations.

fn main() {
    let a = [10, 20, 30];
    let ptr = a.as_ptr(); // SAFETY: index 1 is initialized and inside the live array.
    // Check the observed result against the expected value 20.
    assert_eq!(unsafe { *ptr.add(1) }, 20);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
