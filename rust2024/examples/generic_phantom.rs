//! Lab RUST-184
//! Use a marker to distinguish otherwise identical types.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! PhantomData marks a type-level relationship without storing a value of that
//! type; it can affect variance, drop checking and auto traits.

fn main() {
    struct Metres;
    struct Quantity<U>(u32, std::marker::PhantomData<U>);
    let distance = Quantity::<Metres>(5, std::marker::PhantomData);
    // Check the observed result against the expected value 5.
    assert_eq!(distance.0, 5);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
