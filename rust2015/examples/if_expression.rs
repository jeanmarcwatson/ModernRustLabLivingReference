//! Lab RUST-028
//! Conditional expressions return values.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! if can produce a value; its branches must have compatible types. Here both
//! return static string slices. Similar to C++ conditional expressions but
//! supports blocks.

fn main() {
    fn classify(n: i32) -> &'static str {
        // Select the returned label without a separate mutable result variable.
        if n > 0 {
            "positive"
        } else {
            "other"
        }
    }
    assert_eq!(classify(2), "positive");
    assert_eq!(classify(0), "other");
}

#[test]
fn verify() {
    main();
}
