//! Lab RUST-126
//! Update a count through the entry API.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! The entry API combines lookup and insertion or mutation without a second
//! independent lookup; and_modify runs only for occupied entries.

fn main() {
    let mut counts = std::collections::HashMap::new();
    for word in ["a", "b", "a"] {
        // Obtains an occupied or vacant entry so lookup and conditional insertion can be combined.
        *counts.entry(word).or_insert(0) += 1;
    }
    // Check the observed result against the expected value 2.
    assert_eq!(counts["a"], 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
