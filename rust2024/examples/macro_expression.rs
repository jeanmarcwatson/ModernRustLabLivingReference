//! Lab RUST-189
//! Match expressions in a declarative macro.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! An expr fragment matches Rust expression syntax and substitutes the captured
//! expression during expansion, before runtime.

fn main() {
    macro_rules! pair {
        ($a:expr, $b:expr) => {
            ($a, $b)
        };
    }
    assert_eq!(pair!(1 + 2, 4), (3, 4));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
