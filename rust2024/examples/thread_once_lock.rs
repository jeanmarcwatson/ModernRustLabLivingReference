//! Lab RUST-329
//! Share lazily initialized data across threads.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! OnceLock stores a value initialized at most once successfully and provides
//! shared access after initialization.

fn main() {
    use std::sync::OnceLock;
    let value = OnceLock::new();
    std::thread::scope(|s| {
        s.spawn(|| assert_eq!(*value.get_or_init(|| 42), 42));
        s.spawn(|| assert_eq!(*value.get_or_init(|| 42), 42));
    });
    assert_eq!(value.get(), Some(&42));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
