//! Lab RUST-358
//! Propagate errors inside async functions.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! An async function returning Result can use question mark to finish the
//! future early with an error, just as a synchronous fallible function returns
//! early.

fn main() {
    use std::{
        future::Future,
        task::{Context, Poll, Waker},
    };
    async fn parse(s: &str) -> Result<i32, std::num::ParseIntError> {
        // Converts text through FromStr; malformed or out-of-range input can produce an error.
        s.parse()
    }
    let mut f = std::pin::pin!(parse("7"));
    assert_eq!(
        // Attempts to advance a future; Pending is not failure and requires a later poll after
        // notification.
        f.as_mut().poll(&mut Context::from_waker(Waker::noop())),
        Poll::Ready(Ok(7))
    );
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
