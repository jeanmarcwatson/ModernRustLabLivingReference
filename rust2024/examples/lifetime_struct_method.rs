//! Lab RUST-301
//! Borrow a field independently of the receiver borrow.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A lifetime parameter on a struct relates borrowed fields to their backing
//! storage. Returning a field with its stored lifetime can outlive a temporary
//! borrow of the wrapper.

fn main() {
    struct View<'a>(&'a str);
    impl<'a> View<'a> {
        fn text(&self) -> &'a str {
            self.0
        }
    }
    let s = String::from("abc");
    let result = {
        let v = View(&s);
        v.text()
    };
    // Check the observed result against the expected value "abc".
    assert_eq!(result, "abc");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
