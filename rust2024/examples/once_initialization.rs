//! Lab RUST-167
//! Execute initialization only once.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Once executes initialization at most once successfully across callers; it is
//! a synchronization primitive rather than a value container.

fn main() {
    let once = std::sync::Once::new();
    let mut count = 0;
    once.call_once(|| count += 1);
    once.call_once(|| count += 1);
    // Check the observed result against the expected value 1.
    assert_eq!(count, 1);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
