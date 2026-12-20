//! Lab RUST-210
//! Chain fallible operations.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! and_then invokes the next fallible operation only for Ok, avoiding nested
//! Result values and preserving early failure.

fn main() {
    fn positive(x: i32) -> Result<i32, &'static str> {
        if x > 0 { Ok(x) } else { Err("not positive") }
    }
    assert_eq!(
        positive(3).and_then(|v| positive(v - 4)),
        Err("not positive")
    );
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
