//! Lab RUST-305
//! Reborrow a mutable reference temporarily.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Reborrowing a mutable reference temporarily lends exclusive access without
//! permanently moving the original reference; the original becomes usable when
//! the reborrow ends.

fn main() {
    fn increment(x: &mut i32) {
        *x += 1;
    }
    let mut value = 0;
    let r = &mut value;
    increment(r);
    increment(r);
    // Check the observed result against the expected value 2.
    assert_eq!(*r, 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
