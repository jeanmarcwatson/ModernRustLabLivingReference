//! Lab RUST-172
//! Inspect a path without accessing the filesystem.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Path::extension examines the final path component lexically; it does not
//! verify that a file exists.

fn main() {
    let path = std::path::Path::new("report.txt");
    // Check the observed result against the expected value "txt".
    assert_eq!(path.extension().unwrap(), "txt");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
