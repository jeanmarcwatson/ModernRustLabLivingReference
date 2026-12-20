//! Lab RUST-052
//! Trait objects support runtime dispatch.
//! Feature baseline: Rust 1.27; edition 2018.
//!
//! ## Concept and practical context
//! A trait object combines a pointer to a concrete value with dispatch
//! metadata. Box<dyn Reading> owns the value and calls methods through runtime
//! dispatch. Comparable to a C++ virtual interface but without class
//! inheritance.

fn main() {
    trait Reading {
        fn read(&self) -> i32;
    }
    struct Fixed(i32);
    impl Reading for Fixed {
        fn read(&self) -> i32 {
            self.0
        }
    }
    // Erase the concrete Fixed type behind an owning trait object.
    let sensor: Box<dyn Reading> = Box::new(Fixed(42));
    assert_eq!(sensor.read(), 42);
}

#[test]
fn verify() {
    main();
}
