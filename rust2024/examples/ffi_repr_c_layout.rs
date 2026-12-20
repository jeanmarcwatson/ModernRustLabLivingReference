//! Lab RUST-371
//! Check C-compatible field layout.
//! Edition 2024; historical feature baseline not yet verified.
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
    // Check the observed result against the expected value 4.
    assert_eq!(std::mem::offset_of!(Pair, b), 4);
    // Check the observed result against the expected value 8.
    assert_eq!(std::mem::size_of::<Pair>(), 8);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
