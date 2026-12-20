//! Lab RUST-197
//! Poll an immediately ready future using a safe no-op waker.
//! Feature introduction: Rust 1.48 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Polling a ready future returns Poll::Ready immediately. A Context supplies a
//! Waker; a no-op waker is appropriate only for this controlled demonstration.

fn main() {
    use std::future::{Future, ready};
    use std::task::{Context, Poll, Waker};
    let mut future = Box::pin(ready(7));
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(future.as_mut().poll(&mut cx), Poll::Ready(7));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
