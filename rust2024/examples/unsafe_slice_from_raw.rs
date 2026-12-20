//! Lab RUST-291
//! Construct a slice from valid raw parts.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! from_raw_parts requires a non-null aligned pointer, initialized elements in
//! one allocation, valid length and a lifetime during which shared access is
//! sound.

fn main() {
    let x = [1, 2, 3]; // SAFETY: pointer and length describe the live array.
    let s = unsafe { std::slice::from_raw_parts(x.as_ptr(), x.len()) };
    assert_eq!(s, &[1, 2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
