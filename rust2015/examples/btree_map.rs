//! Lab RUST-060
//! BTreeMap iterates keys in sorted order.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! BTreeMap maintains keys in sorted order and supports ordered traversal.
//! Unlike HashMap, iteration order follows Ord. Compare std::map's ordered
//! interface, not its internal representation.

fn main() {
    use std::collections::BTreeMap;
    let mut map = BTreeMap::new();
    map.insert(2, "b");
    // Insert a smaller key second to distinguish sorted from insertion order.
    map.insert(1, "a");
    assert_eq!(map.keys().cloned().collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn verify() {
    main();
}
