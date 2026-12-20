//! Lab RUST-320
//! Represent recursive data using indirection.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Box provides fixed-size indirection so a recursive enum can have a finite
//! compile-time size; ownership follows the linked nodes.

fn main() {
    enum List {
        End,
        Node(i32, Box<List>),
    }
    fn sum(list: &List) -> i32 {
        match list {
            List::End => 0,
            List::Node(v, next) => v + sum(next),
        }
    }
    let list = List::Node(2, Box::new(List::Node(3, Box::new(List::End))));
    // Check the observed result against the expected value 5.
    assert_eq!(sum(&list), 5);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
