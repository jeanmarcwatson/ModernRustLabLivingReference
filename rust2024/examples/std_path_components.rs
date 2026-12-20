//! Lab RUST-376
//! Inspect platform-independent relative path components.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Path components expose lexical structure without filesystem access;
//! interpretation of prefixes and separators depends on the platform.

fn main() {
    let p = std::path::Path::new("data/file.txt");
    assert_eq!(p.extension().and_then(|s| s.to_str()), Some("txt"));
    assert_eq!(p.file_stem().and_then(|s| s.to_str()), Some("file"));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
