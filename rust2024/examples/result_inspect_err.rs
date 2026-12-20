//! Lab RUST-208
//! Observe failure without consuming it.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Inspection callbacks borrow the selected payload and return the original
//! Result unchanged. Use them for diagnostics, not error recovery.

fn main() {
    let mut seen = "";
    let x: Result<i32, &str> = Err("bad");
    let y = x.inspect_err(|v| seen = v);
    // Check the observed result against the expected value "bad".
    assert_eq!(seen, "bad");
    assert_eq!(y, Err("bad"));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
