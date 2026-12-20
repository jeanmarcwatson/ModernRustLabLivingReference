//! Lab RUST-394
//! Reuse an owned buffer from a simple pool.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A pool transfers owned buffers to callers and accepts them back for reuse,
//! reducing allocation churn; it must define what happens when empty.

fn main() {
    struct Pool(Vec<Vec<u8>>);
    impl Pool {
        fn take(&mut self) -> Vec<u8> {
            self.0.pop().unwrap_or_default()
        }
        fn put(&mut self, mut b: Vec<u8>) {
            b.clear();
            // Appends an element (or character for String); growth can require reallocation.
            self.0.push(b);
        }
    }
    let mut p = Pool(Vec::new());
    let mut b = p.take();
    b.push(1);
    p.put(b);
    assert!(p.take().is_empty());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
