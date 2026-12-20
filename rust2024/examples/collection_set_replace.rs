//! Lab RUST-340
//! Replace an equivalent set element.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! replace installs the supplied equivalent element and returns the previously
//! stored element, useful when equality ignores some fields.

fn main() {
    let mut s = std::collections::HashSet::from([String::from("a")]);
    assert_eq!(s.replace(String::from("a")).as_deref(), Some("a"));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
