//! Lab RUST-356
//! Implement a future with explicit polling state.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! poll_fn constructs a future from a polling closure. State persists between
//! polls; a pending implementation must arrange a wakeup when progress becomes
//! possible.

fn main() {
    use std::{
        future::{Future, poll_fn},
        task::{Context, Poll, Waker},
    };
    let mut first = true;
    let mut f = std::pin::pin!(poll_fn(|cx| {
        if first {
            first = false;
            cx.waker().wake_by_ref();
            Poll::Pending
        } else {
            Poll::Ready(7)
        }
    }));
    let mut cx = Context::from_waker(Waker::noop());
    // Check the observed result against the expected value Poll::Pending.
    assert_eq!(f.as_mut().poll(&mut cx), Poll::Pending);
    assert_eq!(f.as_mut().poll(&mut cx), Poll::Ready(7));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
