//! Lab RUST-191
//! Keep macro-local identifiers separate.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Declarative macro hygiene keeps introduced local bindings distinct from
//! caller bindings, preventing accidental capture of local identifiers.

fn main() {
    macro_rules! local {
        () => {{
            let value = 7;
            value
        }};
    }
    let value = 3;
    // Check the observed result against the expected value 10.
    assert_eq!(local!() + value, 10);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
