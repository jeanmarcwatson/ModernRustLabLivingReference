//! Lab RUST-012
//! Edition 2021 method syntax consumes arrays by value.
//! Feature baseline: Rust 1.53; edition 2021.
//!
//! ## Concept and practical context
//! In Rust 2021, array.into_iter() consumes the array and yields owned
//! elements. This differs from the compatibility behaviour of method syntax in
//! earlier editions. String elements make the ownership transfer meaningful.

fn main() {
    // Collect owned Strings rather than references to the original array.
    let values: Vec<String> = [String::from("a"), String::from("b")].into_iter().collect();
    assert_eq!(values, vec![String::from("a"), String::from("b")]);
}

#[test]
fn verify() {
    main();
}
