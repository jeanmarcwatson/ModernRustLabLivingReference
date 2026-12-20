//! Lab RUST-089
//! Arc supports shared ownership across threads.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Arc uses atomic reference counts for shared ownership across threads when
//! the contained type satisfies the required Send and Sync bounds. Arc alone
//! does not make arbitrary mutation safe.

fn main() {
    use std::sync::Arc;
    let a = Arc::new(42);
    // Clone the shared owner before moving it into the worker.
    let b = Arc::clone(&a);
    let worker = std::thread::spawn(move || *b);
    assert_eq!(worker.join().unwrap(), *a);
}

#[test]
fn verify() {
    main();
}
