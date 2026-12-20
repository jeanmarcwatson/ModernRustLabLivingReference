//! Lab RUST-159
//! Pin an owned value.
//! Feature introduction: Rust 1.33 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Box::pin pins the pointee, not the box handle. Pin restricts moving a !Unpin
//! pointee through safe access; ordinary Unpin types remain movable.

fn main() {
    let value = Box::pin(String::from("fixed"));
    // Check the observed result against the expected value "fixed".
    assert_eq!(value.as_ref().get_ref(), "fixed");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
