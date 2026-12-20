//! Lab RUST-119
//! Insert separators using enumeration.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Enumeration identifies the first item so separators can be inserted only
//! between items, avoiding a trailing delimiter.

fn main() {
    let mut out = String::new();
    for (i, word) in ["a", "b"].iter().enumerate() {
        if i != 0 {
            // Appends an element (or character for String); growth can require reallocation.
            out.push(',');
        }
        // Appends borrowed UTF-8 text to the owned String without taking ownership of the source.
        out.push_str(word);
    }
    // Check the observed result against the expected value b".
    assert_eq!(out, "a,b");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
