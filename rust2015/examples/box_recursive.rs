//! Lab RUST-083
//! Box enables recursive types with finite size.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A recursive enum needs indirection because an inline recursive field would
//! have no finite size. Box owns the next node; matching through a reference
//! avoids consuming the list.

fn main() {
    enum List {
        End,
        Node(i32, Box<List>),
    }
    fn sum(list: &List) -> i32 {
        match *list {
            List::End => 0,
            // Borrow the boxed tail and recurse without moving it out of the list.
            List::Node(n, ref tail) => n + sum(tail),
        }
    }
    let list = List::Node(3, Box::new(List::End));
    assert_eq!(sum(&list), 3);
}

#[test]
fn verify() {
    main();
}
