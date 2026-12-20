//! Lab RUST-337
//! Generate new elements when growing a vector.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! resize_with invokes a generator for each new element when growing; shrinking
//! drops excess elements.

fn main() {
    let mut v = vec![1];
    let mut n = 1;
    v.resize_with(3, || {
        n += 1;
        n
    });
    assert_eq!(v, [1, 2, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
