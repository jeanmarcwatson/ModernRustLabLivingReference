//! Lab RUST-114
//! Inspect the next item without consuming it.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! peek borrows the next item without advancing the logical iterator; a
//! subsequent next consumes that item.

fn main() {
    let mut items = (2..5).peekable();
    assert_eq!(items.peek(), Some(&2));
    assert_eq!(items.next(), Some(2));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
