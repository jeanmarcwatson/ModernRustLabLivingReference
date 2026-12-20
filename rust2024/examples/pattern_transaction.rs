//! Lab RUST-391
//! Commit a staged update only after validation.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Staging changes before validation keeps the original state unchanged on
//! rejection. This is an in-memory commit pattern, not a durable database
//! transaction.

fn main() {
    fn update(value: &mut i32, next: i32) -> Result<(), &'static str> {
        if next < 0 {
            return Err("negative");
        }
        *value = next;
        Ok(())
    }
    let mut value = 2;
    assert!(update(&mut value, -1).is_err());
    // Check the observed result against the expected value 2.
    assert_eq!(value, 2);
    update(&mut value, 5).unwrap();
    // Check the observed result against the expected value 5.
    assert_eq!(value, 5);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
