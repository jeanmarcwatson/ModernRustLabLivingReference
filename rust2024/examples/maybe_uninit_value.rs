//! Lab RUST-194
//! Initialize storage before assuming initialization.
//! Feature introduction: Rust 1.36 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! MaybeUninit permits storage without a valid initialized T. assume_init is
//! sound only after every required element is initialized; partial
//! initialization needs explicit cleanup for Drop types.

fn main() {
    let mut slot = std::mem::MaybeUninit::<u32>::uninit();
    slot.write(7); // SAFETY: the preceding write initialized the entire value.
    let value = unsafe { slot.assume_init() };
    // Check the observed result against the expected value 7.
    assert_eq!(value, 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
