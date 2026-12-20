//! Lab RUST-226
//! Update an existing map entry.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! The entry API combines lookup and insertion or mutation without a second
//! independent lookup; and_modify runs only for occupied entries.

fn main() {
    let mut x = std::collections::HashMap::from([("a", 2)]);
    // Obtains an occupied or vacant entry so lookup and conditional insertion can be combined.
    x.entry("a").and_modify(|v| *v += 1).or_insert(1);
    assert_eq!(x.get("a"), Some(&3));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
