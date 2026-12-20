//! Lab RUST-200
//! Use a distinct type to enforce a domain boundary.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! A newtype is a distinct nominal type even when it wraps a primitive. Private
//! fields and checked constructors can enforce domain invariants.

fn main() {
    struct UserId(u64);
    fn lookup(id: UserId) -> u64 {
        id.0
    }
    // Check the observed result against the expected value 7.
    assert_eq!(lookup(UserId(7)), 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
