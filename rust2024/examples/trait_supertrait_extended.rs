//! Lab RUST-251
//! Require a capability through a supertrait.
//! Edition 2024; feature introduction pending verification.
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
    struct Item;
    impl Named for Item {
        fn name(&self) -> &str {
            "item"
        }
    }
    impl Label for Item {}
    assert_eq!(Item.label(), "[item]");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
