//! Lab RUST-101
//! Take ownership while leaving None.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! take moves the payload out through a mutable reference and leaves None, so
//! the slot remains initialized. This is useful for one-shot resources or state
//! transitions.

fn main() {
    let mut slot = Some(String::from("ready"));
    assert_eq!(slot.take().as_deref(), Some("ready"));
    assert!(slot.is_none());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
