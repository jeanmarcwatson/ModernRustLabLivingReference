//! Lab RUST-322
//! Read the name of a spawned thread.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Thread Builder sets metadata such as a name before spawning; spawning can
//! fail, and the name is useful for diagnostics.

fn main() {
    let worker = std::thread::Builder::new()
        .name("worker".into())
        .spawn(|| std::thread::current().name().map(str::to_owned))
        .unwrap();
    assert_eq!(worker.join().unwrap().as_deref(), Some("worker"));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
