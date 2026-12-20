//! Lab RUST-289
//! Read through a valid raw pointer.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Raw pointer reads require a live, aligned, initialized location valid for
//! the access. Pointer arithmetic must respect allocation bounds; unsafe does
//! not relax these obligations.

fn main() {
    let x = 7;
    let p = &raw const x; // SAFETY: p points to a live initialized integer.
    // Check the observed result against the expected value 7.
    assert_eq!(unsafe { p.read() }, 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
