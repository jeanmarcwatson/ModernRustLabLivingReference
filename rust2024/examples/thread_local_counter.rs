//! Lab RUST-272
//! Maintain independent per-thread state.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Thread-local storage gives each thread an independent instance rather than
//! sharing a mutable global value.

fn main() {
    thread_local! { static COUNT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) }; }
    COUNT.set(3);
    let t = std::thread::spawn(|| {
        COUNT.set(7);
        // Uses the receiver’s checked lookup interface rather than assuming an index or key
        // exists.
        COUNT.get()
    });
    // Check the observed result against the expected value 7.
    assert_eq!(t.join().expect("join"), 7);
    // Check the observed result against the expected value 3.
    assert_eq!(COUNT.get(), 3);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
