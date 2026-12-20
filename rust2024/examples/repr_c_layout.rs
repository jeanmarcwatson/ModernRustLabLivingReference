//! Lab RUST-195
//! Inspect a C-compatible structure layout.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! repr(C) uses C-compatible field layout rules, including alignment padding.
//! It does not make every field type FFI-safe or define a portable wire format.

fn main() {
    #[repr(C)]
    struct Pair {
        a: u32,
        b: u32,
    }
    // Check the observed result against the expected value 8.
    assert_eq!(std::mem::size_of::<Pair>(), 8);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
