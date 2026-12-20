//! Lab RUST-283
//! Borrow data across an await point.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! An async future may borrow data across suspension; the referent must remain
//! valid until the future no longer needs it.

fn main() {
    use std::future::ready;
    use std::task::{Context, Poll, Waker};
    async fn length(s: &str) -> usize {
        ready(()).await;
        s.len()
    }
    let x = String::from("abc");
    let mut f = std::pin::pin!(length(&x));
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(f.as_mut().poll(&mut cx), Poll::Ready(3));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
