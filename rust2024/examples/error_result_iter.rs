//! Lab RUST-355
//! Iterate over successful result values.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Result iteration yields one success value or no values for an error; this
//! deliberately discards error information.

fn main() {
    let values = [Ok(1), Err("bad"), Ok(3)];
    assert_eq!(values.into_iter().flatten().collect::<Vec<_>>(), [1, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
