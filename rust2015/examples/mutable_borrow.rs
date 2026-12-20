//! Lab RUST-003
//! Exclusive mutable access.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! An &mut reference grants exclusive access for its borrow duration.
//! Dereferencing it permits mutation of the original value. Unlike C++ mutable
//! references, competing access is restricted by the compiler.

fn main() {
    let mut n = 4;
    {
        let reference = &mut n;
        // Update n through its exclusive borrow rather than copying n.
        *reference += 2;
    }
    assert_eq!(n, 6);
}

#[test]
fn verify() {
    main();
}
