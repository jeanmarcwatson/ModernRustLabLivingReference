//! Lab RUST-262
//! Exchange a value without dropping it.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! mem::replace installs an explicitly supplied replacement and returns the old
//! value without dropping either during the exchange.

fn main() {
    let mut x = String::from("old");
    let y = std::mem::replace(&mut x, String::from("new"));
    // Check the observed result against the expected value "old".
    assert_eq!(y, "old");
    // Check the observed result against the expected value "new".
    assert_eq!(x, "new");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
