//! Lab RUST-098
//! LazyLock initializes a value on first access.
//! Feature baseline: Rust 1.80; edition 2021.
//!
//! ## Concept and practical context
//! LazyLock initializes its value on first access and synchronizes concurrent
//! initialization. A static LazyLock can hold an owned String without
//! constructing it at compile time.

fn main() {
    use std::sync::LazyLock;
    // Declare a deferred initializer for a program-wide value.
    static VALUE: LazyLock<String> = LazyLock::new(|| String::from("ready"));
    assert_eq!(VALUE.as_str(), "ready");
}

#[test]
fn verify() {
    main();
}
