//! Lab RUST-054
//! Where clauses express generic constraints.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A where clause expresses generic constraints separately from the parameter
//! list. PartialEq permits equality comparison without requiring a total
//! ordering.

fn main() {
    fn same<T>(a: T, b: T) -> bool
    where
        // Require only the capability actually used by the function.
        T: PartialEq,
    {
        a == b
    }
    assert!(same(2, 2));
    assert!(!same(2, 3));
}

#[test]
fn verify() {
    main();
}
