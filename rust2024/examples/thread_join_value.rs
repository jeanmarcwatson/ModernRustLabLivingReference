//! Lab RUST-164
//! Recover a worker return value.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! join waits for a worker and returns its result, or a panic payload if the
//! worker unwinds.

fn main() {
    let worker = std::thread::spawn(|| 6 * 7);
    // Check the observed result against the expected value 42.
    assert_eq!(worker.join().unwrap(), 42);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
