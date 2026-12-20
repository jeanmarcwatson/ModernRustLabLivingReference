//! Lab RUST-330
//! Move a Send value across a thread boundary.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Send permits transferring ownership across threads; it does not by itself
//! permit sharing references concurrently, which is governed by Sync.

fn main() {
    fn roundtrip<T: Send + 'static>(x: T) -> T {
        std::thread::spawn(move || x).join().unwrap()
    }
    // Check the observed result against the expected value "hello".
    assert_eq!(roundtrip(String::from("hello")), "hello");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
