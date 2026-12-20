//! Lab RUST-295
//! Enforce domain distinctions with a newtype.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A newtype is a distinct nominal type even when it wraps a primitive. Private
//! fields and checked constructors can enforce domain invariants.

fn main() {
    struct Metres(u32);
    fn double(x: Metres) -> Metres {
        Metres(x.0 * 2)
    }
    // Check the observed result against the expected value 6.
    assert_eq!(double(Metres(3)).0, 6);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
