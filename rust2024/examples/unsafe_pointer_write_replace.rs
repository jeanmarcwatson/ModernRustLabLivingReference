//! Lab RUST-370
//! Replace an initialized value through a raw pointer.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Pointer replacement requires a valid initialized writable location and
//! returns the old value without dropping it during the replacement.

fn main() {
    let mut value = String::from("old");
    let ptr = &raw mut value; // SAFETY: pointer is valid, aligned and exclusively accessible here.
    let old = unsafe { std::ptr::replace(ptr, String::from("new")) };
    // Check the observed result against the expected value "old".
    assert_eq!(old, "old");
    // Check the observed result against the expected value "new".
    assert_eq!(value, "new");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
