//! Lab RUST-192
//! Read a valid aligned pointer while its referent lives.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Raw pointer reads require a live, aligned, initialized location valid for
//! the access. Pointer arithmetic must respect allocation bounds; unsafe does
//! not relax these obligations.

fn main() {
    let value = 42;
    let ptr = &value as *const i32; // SAFETY: ptr points to a live, aligned initialized i32.
    let read = unsafe { *ptr };
    // Check the observed result against the expected value 42.
    assert_eq!(read, 42);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
