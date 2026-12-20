//! Lab RUST-075
//! A closure can mutate a captured binding.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A closure that mutates a captured variable implements FnMut and generally
//! needs a mutable binding to call repeatedly. The captured exclusive borrow
//! restricts competing access.

fn main() {
    let mut total = 0;
    // Capture total mutably so successive calls update the same state.
    let mut add = |n| total += n;
    add(2);
    add(3);
    assert_eq!(total, 5);
}

#[test]
fn verify() {
    main();
}
