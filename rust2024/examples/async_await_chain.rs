//! Lab RUST-282
//! Await multiple immediately ready futures.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! await suspends the enclosing future when a child is pending and resumes it
//! when polled again. Immediately ready children need no suspension.

fn main() {
    use std::future::ready;
    use std::task::{Context, Poll, Waker};
    let mut f = std::pin::pin!(async { ready(2).await + ready(3).await });
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(f.as_mut().poll(&mut cx), Poll::Ready(5));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
