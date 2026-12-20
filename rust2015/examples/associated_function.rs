//! Lab RUST-042
//! Associated functions need no receiver.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! An associated function has no self receiver and is called through the type.
//! Self denotes the implementing type. Similar to a C++ static member factory.

fn main() {
    struct Point(i32, i32);
    impl Point {
        // Construct a Point without requiring an existing instance.
        fn origin() -> Self {
            Point(0, 0)
        }
    }
    let p = Point::origin();
    assert_eq!((p.0, p.1), (0, 0));
}

#[test]
fn verify() {
    main();
}
