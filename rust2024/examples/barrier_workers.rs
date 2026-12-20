//! Lab RUST-166
//! Synchronize two participants.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! A barrier waits until the configured number of participants arrive, then
//! releases them; it does not impose an order on subsequent work.

fn main() {
    let barrier = std::sync::Barrier::new(2);
    std::thread::scope(|s| {
        s.spawn(|| {
            barrier.wait();
        });
        barrier.wait();
    });
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
