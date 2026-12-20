//! Lab RUST-188
//! Invoke a stateful closure twice.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! FnMut permits mutation of captured state and requires mutable access to the
//! closure for repeated calls.

fn main() {
    fn twice<F: FnMut()>(mut f: F) {
        f();
        f();
    }
    let mut count = 0;
    twice(|| count += 1);
    // Check the observed result against the expected value 2.
    assert_eq!(count, 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
