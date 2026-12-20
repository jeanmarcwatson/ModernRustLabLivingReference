//! Lab RUST-339
//! Look up owned string keys using borrowed strings.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! String keys can be queried with &str through Borrow, avoiding temporary
//! allocation; borrowed equality and hashing must agree with the owned key.

fn main() {
    let m = std::collections::HashMap::from([(String::from("key"), 7)]);
    assert_eq!(m.get("key"), Some(&7));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
