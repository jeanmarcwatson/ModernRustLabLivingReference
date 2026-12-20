//! Lab RUST-186
//! Return a borrow tied only to the first argument.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! The return lifetime is tied to the first argument, not the second. Lifetime
//! annotations describe borrow relationships rather than extending storage
//! lifetime.

fn main() {
    fn first<'a>(a: &'a str, _: &str) -> &'a str {
        a
    }
    let a = String::from("a");
    let result;
    {
        let b = String::from("b");
        result = first(&a, &b);
    }
    // Check the observed result against the expected value "a".
    assert_eq!(result, "a");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
