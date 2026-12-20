//! Lab RUST-051
//! Traits can supply default method implementations.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A trait can provide a default method body that implementers inherit or
//! override. This shares behaviour without requiring a base class or inherited
//! data layout.

fn main() {
    trait Label {
        fn label(&self) -> &'static str {
            "default"
        }
    }
    struct Sensor;
    // Use the default label by supplying no override.
    impl Label for Sensor {}
    assert_eq!(Sensor.label(), "default");
}

#[test]
fn verify() {
    main();
}
