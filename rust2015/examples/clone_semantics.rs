//! Lab RUST-034
//! Clone explicitly duplicates owned data.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Clone explicitly duplicates a value according to its implementation.
//! String::clone creates independent owned contents, unlike Rc::clone which
//! shares ownership. Compare explicit C++ copy construction.

fn main() {
    let mut a = String::from("a");
    // Clone the string before mutating a, so b retains its original contents.
    let b = a.clone();
    a.push('b');
    assert_eq!(b, "a");
    assert_eq!(a, "ab");
}

#[test]
fn verify() {
    main();
}
