//! Lab RUST-317
//! Use copy-on-write with Arc.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Arc::make_mut provides copy-on-write mutation when strong owners share the
//! allocation; atomic reference counting alone does not make arbitrary payload
//! mutation safe.

fn main() {
    use std::sync::Arc;
    let mut a = Arc::new(String::from("a"));
    let b = Arc::clone(&a);
    Arc::make_mut(&mut a).push('b');
    // Check the observed result against the expected value "a".
    assert_eq!(&*b, "a");
    // Check the observed result against the expected value "ab".
    assert_eq!(&*a, "ab");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
