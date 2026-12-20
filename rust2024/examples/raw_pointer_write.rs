//! Lab RUST-193
//! Write through an exclusive raw pointer.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Writing through a raw pointer requires valid aligned writable storage and
//! compliance with aliasing rules. The pointer itself does not enforce
//! exclusive access.

fn main() {
    let mut value = 1;
    let ptr = &mut value as *mut i32; // SAFETY: the pointer is valid and no competing access occurs.
    unsafe {
        *ptr = 9;
    }
    // Check the observed result against the expected value 9.
    assert_eq!(value, 9);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
