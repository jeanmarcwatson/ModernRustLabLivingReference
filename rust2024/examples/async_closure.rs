//! Lab RUST-017
//! Construct a future using an async closure.
//! Feature baseline: Rust 1.85; edition 2024.
//!
//! ## Concept and practical context
//! An async closure returns a future when called; it can also borrow captures
//! in ways ordinary closures returning async blocks cannot always express. This
//! example checks the output type, not execution.

fn main() {
    let calculate = async |n: u32| n * 2;
    fn accepts_future<F: std::future::Future<Output = u32>>(_: F) {}
    // Construct and discard the future; 42 is not computed by polling here.
    accepts_future(calculate(21));
}

#[test]
fn verify() {
    main();
}
