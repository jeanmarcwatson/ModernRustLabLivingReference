//! Lab RUST-086
//! Cell permits interior mutation of Copy values.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Cell permits interior mutation through shared references by moving or
//! copying values, without exposing ordinary references to its contents. get
//! requires Copy; Cell is not Sync.

fn main() {
    use std::cell::Cell;
    let c = Cell::new(2);
    // Replace the contained integer without a mutable binding for c.
    c.set(7);
    assert_eq!(c.get(), 7);
}

#[test]
fn verify() {
    main();
}
