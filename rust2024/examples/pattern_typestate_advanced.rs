//! Lab RUST-386
//! Encode state transitions in distinct types.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Distinct state types expose only operations valid in that state; consuming
//! transitions prevent reuse of the previous state binding.

fn main() {
    struct Closed;
    struct Open;
    impl Closed {
        fn open(self) -> Open {
            Open
        }
    }
    impl Open {
        fn read(&self) -> i32 {
            42
        }
    }
    let handle = Closed.open();
    // Check the observed result against the expected value 42.
    assert_eq!(handle.read(), 42);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
