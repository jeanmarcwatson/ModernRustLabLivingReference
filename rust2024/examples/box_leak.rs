//! Lab RUST-158
//! Demonstrate deliberate lifetime extension with a tiny allocation.
//! Feature introduction: Rust 1.26 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Box::leak consumes the box and returns a reference with an extended
//! lifetime. The allocation is deliberately not automatically freed.

fn main() {
    let value = Box::leak(Box::new(5));
    *value += 1;
    // Check the observed result against the expected value 6.
    assert_eq!(*value, 6);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
