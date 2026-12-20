//! Lab RUST-183
//! Associate a constant with an implementation.
//! Feature introduction: Rust 1.20 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! An associated constant belongs to an implementation and can be accessed
//! through the implementing type or a generic trait bound.

fn main() {
    trait Limit {
        const MAX: u32;
    }
    struct Small;
    impl Limit for Small {
        const MAX: u32 = 8;
    }
    // Check the observed result against the expected value 8.
    assert_eq!(<Small as Limit>::MAX, 8);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
