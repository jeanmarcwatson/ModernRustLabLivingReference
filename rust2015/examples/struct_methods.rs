//! Lab RUST-041
//! Methods access fields through self.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Methods use a receiver such as &mut self to access an instance. An exclusive
//! receiver permits changing fields. Unlike C++ implicit this, Rust makes
//! receiver ownership explicit.

fn main() {
    struct Counter {
        value: i32,
    }
    impl Counter {
        // Require exclusive access to the Counter for mutation.
        fn increment(&mut self) {
            self.value += 1;
        }
    }
    let mut c = Counter { value: 0 };
    c.increment();
    assert_eq!(c.value, 1);
}

#[test]
fn verify() {
    main();
}
