//! Lab RUST-388
//! Separate storage behind a repository interface.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A repository trait separates storage operations from consumers, enabling in-
//! memory substitutes and alternative persistence implementations.

fn main() {
    trait Repository {
        fn get(&self, id: u32) -> Option<&str>;
    }
    struct Memory(std::collections::BTreeMap<u32, String>);
    impl Repository for Memory {
        fn get(&self, id: u32) -> Option<&str> {
            // Transforms successful/present values or iterator items without requiring an explicit
            // loop; the receiver determines the semantics.
            self.0.get(&id).map(String::as_str)
        }
    }
    let repo = Memory(std::collections::BTreeMap::from([(
        1,
        String::from("item"),
    )]));
    assert_eq!(repo.get(1), Some("item"));
    // Check the observed result against the expected value None.
    assert_eq!(repo.get(2), None);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
