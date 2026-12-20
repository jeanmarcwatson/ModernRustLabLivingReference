//! Lab RUST-187
//! Consume a captured value through FnOnce.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! FnOnce permits consuming captured values; invoking it takes ownership of the
//! closure.

fn main() {
    fn invoke<F: FnOnce() -> String>(f: F) -> String {
        f()
    }
    let text = String::from("owned");
    // Check the observed result against the expected value "owned".
    assert_eq!(invoke(move || text), "owned");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
