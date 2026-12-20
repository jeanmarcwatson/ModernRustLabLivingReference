//! Lab RUST-245
//! Replace invalid UTF-8 bytes.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! from_utf8_lossy replaces malformed UTF-8 with the replacement character and
//! can borrow valid input without allocating.

fn main() {
    let x = vec![b'a', 255];
    // Check the observed result against the expected value "a�".
    assert_eq!(String::from_utf8_lossy(&x), "a�");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
