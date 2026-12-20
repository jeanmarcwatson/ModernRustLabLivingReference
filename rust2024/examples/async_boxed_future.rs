//! Lab RUST-360
//! Erase a future type behind a pinned box.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Pin<Box<dyn Future<Output = T>>> erases the concrete future type while
//! keeping the pointee pinned for polling; it introduces allocation and dynamic
//! dispatch.

fn main() {
    use std::{
        future::Future,
        pin::Pin,
        task::{Context, Poll, Waker},
    };
    fn value() -> Pin<Box<dyn Future<Output = i32>>> {
        Box::pin(async { 8 })
    }
    assert_eq!(
        value()
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(8)
    );
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
