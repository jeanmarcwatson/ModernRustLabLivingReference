//! Lab RUST-039
//! A struct can hold a borrowed field.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A struct containing a reference needs a lifetime parameter describing how
//! long its borrowed field is valid. View does not own the string; it cannot
//! outlive the referenced data.

fn main() {
    struct View<'a> {
        text: &'a str,
    }
    let owned = String::from("data");
    // Borrow owned into the view without allocating a second string.
    let view = View { text: &owned };
    assert_eq!(view.text, "data");
}

#[test]
fn verify() {
    main();
}
