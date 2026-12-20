//! Lab RUST-053
//! Associated types link an output type to an implementation.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! An associated type is chosen by each trait implementation and can be
//! referenced as Self::Output. It avoids adding a separate generic parameter to
//! every use of the trait.

fn main() {
    trait Source {
        type Output;
        fn read(&self) -> Self::Output;
    }
    struct Sensor;
    impl Source for Sensor {
        // Bind Sensor's output type to i32 for this implementation.
        type Output = i32;
        fn read(&self) -> i32 {
            42
        }
    }
    assert_eq!(Sensor.read(), 42);
}

#[test]
fn verify() {
    main();
}
