//! Lab RUST-011
//! Construct a future without executing it; an executor is covered later.
//! Feature baseline: Rust 1.39; edition 2018.
//!
//! ## Concept and practical context
//! Calling an async fn constructs a future whose body runs when polled. The
//! future has an Output type but is not itself that output. No executor or OS
//! thread is created by the call.

fn main() {
    async fn reading() -> u32 {
        42
    }
    fn accepts_future<F: std::future::Future<Output = u32>>(_: F) {}
    // Check the future type and then drop it without polling.
    accepts_future(reading());
}

#[test]
fn verify() {
    main();
}
