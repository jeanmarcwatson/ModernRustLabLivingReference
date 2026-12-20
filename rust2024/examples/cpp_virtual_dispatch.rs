//! Lab RUST-399
//! Use dynamic dispatch instead of virtual inheritance.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A trait object erases the concrete implementation behind a pointer and
//! dispatches through a vtable. Unlike C++ virtual inheritance, it does not
//! establish a class hierarchy.

fn main() {
    trait Operation {
        fn apply(&self, x: i32) -> i32;
    }
    struct Double;
    impl Operation for Double {
        fn apply(&self, x: i32) -> i32 {
            x * 2
        }
    }
    fn run(op: &dyn Operation, x: i32) -> i32 {
        op.apply(x)
    }
    // Check the observed result against the expected value 6.
    assert_eq!(run(&Double, 3), 6);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
