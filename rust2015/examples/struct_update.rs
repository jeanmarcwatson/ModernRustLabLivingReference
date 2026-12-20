//! Lab RUST-043
//! Struct update copies remaining Copy fields.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Struct update syntax fills unspecified fields from another value of the same
//! type. Copy fields are copied; non-Copy fields may be moved. It is not
//! necessarily a deep copy.

fn main() {
    struct Point {
        x: i32,
        y: i32,
    }
    let a = Point { x: 1, y: 2 };
    // Override x while taking y from a.
    let b = Point { x: 3, ..a };
    assert_eq!((b.x, b.y), (3, 2));
}

#[test]
fn verify() {
    main();
}
