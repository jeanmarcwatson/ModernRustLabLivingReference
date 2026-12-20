//! Lab RUST-271
//! Name a worker thread.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Thread Builder sets metadata such as a name before spawning; spawning can
//! fail, and the name is useful for diagnostics.

fn main() {
    let t = std::thread::Builder::new()
        .name("worker".into())
        .spawn(|| std::thread::current().name().map(str::to_owned))
        .expect("spawn");
    assert_eq!(t.join().expect("join").as_deref(), Some("worker"));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
