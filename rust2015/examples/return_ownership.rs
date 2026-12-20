//! Lab RUST-036
//! A function can return an owned allocation.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Returning String transfers ownership to the caller, so the buffer survives
//! the callee scope. Returning a reference to a local String would be invalid.
//! Compare returning std::string by value.

fn main() {
    fn make() -> String {
        // Construct an owned value that can leave the function safely.
        String::from("ready")
    }
    assert_eq!(make(), "ready");
}

#[test]
fn verify() {
    main();
}
