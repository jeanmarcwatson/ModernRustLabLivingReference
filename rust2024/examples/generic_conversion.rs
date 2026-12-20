//! Lab RUST-185
//! Accept multiple input types through Into.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! An Into bound accepts inputs convertible to a target type and performs
//! conversion at the boundary; conversion consumes the input.

fn main() {
    fn owned<T: Into<String>>(value: T) -> String {
        value.into()
    }
    assert_eq!(owned("text"), owned(String::from("text")));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
