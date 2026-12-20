//! Lab RUST-281
//! Poll a ready future directly.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Polling a ready future returns Poll::Ready immediately. A Context supplies a
//! Waker; a no-op waker is appropriate only for this controlled demonstration.

fn main() {
    use std::future::ready;
    use std::task::{Context, Poll, Waker};
    let mut f = std::pin::pin!(ready(7));
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(f.as_mut().poll(&mut cx), Poll::Ready(7));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
