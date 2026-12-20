//! Lab RUST-257
//! Store heterogeneous implementations.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A trait object erases the concrete implementation behind a pointer and
//! dispatches through a vtable. Unlike C++ virtual inheritance, it does not
//! establish a class hierarchy.

fn main() {
    trait Area {
        fn area(&self) -> u32;
    }
    struct Square(u32);
    struct Rectangle(u32, u32);
    impl Area for Square {
        fn area(&self) -> u32 {
            self.0 * self.0
        }
    }
    impl Area for Rectangle {
        fn area(&self) -> u32 {
            self.0 * self.1
        }
    }
    let x: Vec<Box<dyn Area>> = vec![Box::new(Square(2)), Box::new(Rectangle(2, 3))];
    // Check the observed result against the expected value 10.
    assert_eq!(x.iter().map(|v| v.area()).sum::<u32>(), 10);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
