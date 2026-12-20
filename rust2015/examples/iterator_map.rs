//! Lab RUST-067
//! Map transforms each item lazily.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! map lazily transforms each iterator item; collect drives iteration and
//! chooses a destination collection. Comparable to a C++ transform view
//! followed by materialization.

fn main() {
    // Double each range element before collecting the results.
    let values: Vec<_> = (1..4).map(|n| n * 2).collect();
    assert_eq!(values, vec![2, 4, 6]);
}

#[test]
fn verify() {
    main();
}
