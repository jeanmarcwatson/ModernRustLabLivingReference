//! Lab RUST-368
//! Initialize every element before assuming initialization.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! MaybeUninit permits storage without a valid initialized T. assume_init is
//! sound only after every required element is initialized; partial
//! initialization needs explicit cleanup for Drop types.

fn main() {
    use std::mem::MaybeUninit;
    let mut slot = MaybeUninit::<[u32; 2]>::uninit();
    slot.write([4, 5]); // SAFETY: write initialized the entire array.
    assert_eq!(unsafe { slot.assume_init() }, [4, 5]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
