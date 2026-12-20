//! Lab RUST-198
//! Observe a future that never becomes ready.
//! Feature introduction: Rust 1.48 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! A pending future returns Poll::Pending rather than blocking. A real executor
//! relies on wake notifications to schedule another poll.

fn main() {
    use std::future::{Future, pending};
    use std::task::{Context, Poll, Waker};
    let mut future = Box::pin(pending::<u32>());
    let mut cx = Context::from_waker(Waker::noop());
    // Check the observed result against the expected value Poll::Pending.
    assert_eq!(future.as_mut().poll(&mut cx), Poll::Pending);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
