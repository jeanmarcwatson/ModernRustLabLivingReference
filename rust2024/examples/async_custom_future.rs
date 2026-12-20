//! Lab RUST-359
//! Implement Future for a custom type.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Future::poll receives a pinned mutable receiver and a Context. It must
//! return promptly and arrange wakeups when pending work can progress.

fn main() {
    use std::{
        future::Future,
        pin::Pin,
        task::{Context, Poll, Waker},
    };
    struct Value(i32);
    impl Future for Value {
        type Output = i32;
        fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<i32> {
            Poll::Ready(self.0)
        }
    }
    let mut f = std::pin::pin!(Value(9));
    assert_eq!(
        // Attempts to advance a future; Pending is not failure and requires a later poll after
        // notification.
        f.as_mut().poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(9)
    );
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
