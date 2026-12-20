//! Lab RUST-354
//! Observe success and failure without changing the result.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Inspection callbacks borrow the selected payload and return the original
//! Result unchanged. Use them for diagnostics, not error recovery.

fn main() {
    fn observe(r: Result<i32, &str>) -> (Result<i32, &str>, bool) {
        let mut seen = false;
        let r = r.inspect_err(|_| seen = true);
        (r, seen)
    }
    assert_eq!(observe(Ok(1)), (Ok(1), false));
    assert_eq!(observe(Err("x")), (Err("x"), true));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
