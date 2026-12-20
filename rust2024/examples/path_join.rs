//! Lab RUST-173
//! Join platform-independent path components.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Path::join combines path components using platform rules; an absolute right-
//! hand path can replace the base.

fn main() {
    let path = std::path::Path::new("data").join("report.txt");
    // Check the observed result against the expected value "report.txt".
    assert_eq!(path.file_name().unwrap(), "report.txt");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
