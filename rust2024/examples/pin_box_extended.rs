//! Lab RUST-270
//! Pin a heap allocation.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Box::pin pins the pointee, not the box handle. Pin restricts moving a !Unpin
//! pointee through safe access; ordinary Unpin types remain movable.

fn main() {
    let x = Box::pin(String::from("abc"));
    // Check the observed result against the expected value "abc".
    assert_eq!(x.as_ref().get_ref(), "abc");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
