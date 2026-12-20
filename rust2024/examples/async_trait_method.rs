//! Lab RUST-284
//! Define an asynchronous trait method.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! An async trait method describes an implementation-specific future. Generic
//! dispatch can use it directly; dynamic dispatch requires additional design.

fn main() {
    use std::task::{Context, Poll, Waker};
    trait Read {
        async fn read(&self) -> u32;
    }
    struct Source;
    impl Read for Source {
        async fn read(&self) -> u32 {
            7
        }
    }
    let mut f = std::pin::pin!(Source.read());
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(f.as_mut().poll(&mut cx), Poll::Ready(7));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
