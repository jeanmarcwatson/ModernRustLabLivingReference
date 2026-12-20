//! Lab RUST-058
//! Hash maps associate keys with values.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! HashMap associates unique keys with values using hashing and equality. get
//! returns Option<&V>, borrowing the stored value. Iteration order is
//! unspecified, unlike BTreeMap.

fn main() {
    use std::collections::HashMap;
    let mut map = HashMap::new();
    map.insert("sensor", 42);
    // Look up the value by key without taking ownership.
    assert_eq!(map.get("sensor"), Some(&42));
    assert_eq!(map.get("missing"), None);
    assert_eq!(map.insert("sensor", 43), Some(42));
    assert_eq!(map.get("sensor"), Some(&43));
}

#[test]
fn verify() {
    main();
}
