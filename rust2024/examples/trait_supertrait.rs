//! Lab RUST-181
//! Require another trait as part of an interface.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! A supertrait requires implementors to satisfy another trait, allowing code
//! using the derived trait to rely on that capability.

fn main() {
    trait Named {
        fn name(&self) -> &str;
    }
    trait Label: Named {
        fn label(&self) -> String {
            format!("[{}]", self.name())
        }
    }
    struct Device;
    impl Named for Device {
        fn name(&self) -> &str {
            "sensor"
        }
    }
    impl Label for Device {}
    assert_eq!(Device.label(), "[sensor]");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
