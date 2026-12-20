//! Lab RUST-005
//! Static dispatch through trait bounds.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A trait specifies required behaviour. The Area bound permits measure to call
//! area on any implementing type; generic calls normally use static dispatch.
//! Compare C++ constrained templates rather than base-class inheritance.

fn main() {
    trait Area {
        fn area(&self) -> u32;
    }
    struct Square(u32);
    impl Area for Square {
        fn area(&self) -> u32 {
            self.0 * self.0
        }
    }
    // The bound makes area available without requiring a particular concrete shape.
    fn measure<T: Area>(shape: &T) -> u32 {
        shape.area()
    }
    assert_eq!(measure(&Square(5)), 25);
}

#[test]
fn verify() {
    main();
}
