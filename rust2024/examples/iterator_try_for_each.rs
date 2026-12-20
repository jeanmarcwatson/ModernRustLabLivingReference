//! Lab RUST-220
//! Stop iteration on the first error.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Fallible iteration stops at the first failure. try_fold carries an
//! accumulator; try_for_each is useful for fallible side effects.

fn main() {
    let mut seen = Vec::new();
    // Converts the receiver into an iterator; owned collections generally transfer their elements,
    // while references yield borrows.
    let r = [1, 2, 0, 3].into_iter().try_for_each(|v| {
        if v == 0 {
            Err("zero")
        } else {
            // Appends an element (or character for String); growth can require reallocation.
            seen.push(v);
            Ok(())
        }
    });
    assert_eq!(r, Err("zero"));
    assert_eq!(seen, vec![1, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
