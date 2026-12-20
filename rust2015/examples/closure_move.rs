//! Lab RUST-076
//! Move closures take ownership of captures.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! move forces captured values into the closure environment. An owned String
//! can therefore travel with the closure; move does not by itself make a
//! closure FnOnce-only.

fn main() {
    let text = String::from("ready");
    // Transfer text into the closure while merely borrowing it during each call.
    let read = move || text.len();
    assert_eq!(read(), 5);
    // Reading the capture does not consume it.
    assert_eq!(read(), 5);
}

#[test]
fn verify() {
    main();
}
