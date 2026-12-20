//! Lab RUST-207
//! Observe success without changing the result.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Inspection callbacks borrow the selected payload and return the original
//! Result unchanged. Use them for diagnostics, not error recovery.

fn main() {
    let mut seen = 0;
    let x: Result<i32, &str> = Ok(7);
    let y = x.inspect(|v| seen = *v);
    // Check the observed result against the expected value 7.
    assert_eq!(seen, 7);
    assert_eq!(y, Ok(7));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
