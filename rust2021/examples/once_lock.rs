//! Lab RUST-015
//! Initialize shared storage once.
//! Feature baseline: Rust 1.70; edition 2021.
//!
//! ## Concept and practical context
//! OnceLock stores a value initialized at most once successfully. get_or_init
//! returns a shared reference and skips the initializer when already populated.
//! Useful for thread-safe deferred configuration.

fn main() {
    let cell = std::sync::OnceLock::new();
    assert_eq!(*cell.get_or_init(|| 42), 42);
    // The second initializer must not replace the first value.
    assert_eq!(*cell.get_or_init(|| 99), 42);
}

#[test]
fn verify() {
    main();
}
