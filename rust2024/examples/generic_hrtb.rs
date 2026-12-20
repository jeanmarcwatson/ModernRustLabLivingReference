//! Lab RUST-259
//! Accept a callback for any input lifetime.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A higher-ranked bound for all lifetimes requires the callback to accept
//! references with any suitable lifetime, not just one chosen by the caller.

fn main() {
    fn apply<F>(f: F) -> usize
    where
        F: for<'a> Fn(&'a str) -> usize,
    {
        let x = String::from("abc");
        f(&x)
    }
    // Check the observed result against the expected value 3.
    assert_eq!(apply(str::len), 3);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
