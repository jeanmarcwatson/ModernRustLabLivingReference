//! Lab RUST-304
//! Move owned data into a static-bound closure.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A static bound on a type excludes borrowed data with shorter lifetimes; it
//! does not require the value itself to live forever.

fn main() {
    fn invoke(f: impl FnOnce() -> String + 'static) -> String {
        f()
    }
    let text = String::from("owned");
    // Check the observed result against the expected value "owned".
    assert_eq!(invoke(move || text), "owned");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
