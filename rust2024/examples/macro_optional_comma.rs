//! Lab RUST-285
//! Accept an optional trailing comma.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! An optional repetition of a comma accepts either spelling of a trailing
//! delimiter without changing the generated expression.

fn main() {
    macro_rules! total { ($($x:expr),+ $(,)?) => { 0 $(+ $x)+ }; }
    let x = total!(1, 2, 3,);
    // Check the observed result against the expected value 6.
    assert_eq!(x, 6);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
