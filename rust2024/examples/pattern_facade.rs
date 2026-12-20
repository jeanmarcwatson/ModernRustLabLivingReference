//! Lab RUST-395
//! Expose a small interface over internal operations.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A facade exposes a smaller interface over internal operations, keeping
//! orchestration details out of callers.

fn main() {
    struct Service;
    impl Service {
        fn process(&self, input: &str) -> Option<i32> {
            let value = input.trim().parse::<i32>().ok()?;
            value.checked_mul(2)
        }
    }
    assert_eq!(Service.process(" 4 "), Some(8));
    // Check the observed result against the expected value None.
    assert_eq!(Service.process("bad"), None);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
