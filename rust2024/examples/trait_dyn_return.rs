//! Lab RUST-310
//! Return heterogeneous implementations behind a trait object.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A trait object erases the concrete implementation behind a pointer and
//! dispatches through a vtable. Unlike C++ virtual inheritance, it does not
//! establish a class hierarchy.

fn main() {
    trait Value {
        fn value(&self) -> i32;
    }
    struct A;
    struct B;
    impl Value for A {
        fn value(&self) -> i32 {
            1
        }
    }
    impl Value for B {
        fn value(&self) -> i32 {
            2
        }
    }
    fn choose(flag: bool) -> Box<dyn Value> {
        if flag { Box::new(A) } else { Box::new(B) }
    }
    // Check the observed result against the expected value 2.
    assert_eq!(choose(false).value(), 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
