//! Lab RUST-357
//! Transfer owned data into a future.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! async move transfers captured ownership into the future. The body executes
//! when polled, not when the future is constructed.

fn main() {
    use std::{
        future::Future,
        task::{Context, Poll, Waker},
    };
    let s = String::from("abc");
    let mut f = std::pin::pin!(async move { s.len() });
    assert_eq!(
        // Attempts to advance a future; Pending is not failure and requires a later poll after
        // notification.
        f.as_mut().poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(3)
    );
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
