//! Lab RUST-260
//! Store a borrowed field without allocating.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A lifetime parameter on a struct relates borrowed fields to their backing
//! storage. Returning a field with its stored lifetime can outlive a temporary
//! borrow of the wrapper.

fn main() {
    struct Record<'a> {
        name: &'a str,
    }
    impl Record<'_> {
        fn len(&self) -> usize {
            self.name.len()
        }
    }
    let x = String::from("abc");
    let r = Record { name: &x };
    // Check the observed result against the expected value 3.
    assert_eq!(r.len(), 3);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
