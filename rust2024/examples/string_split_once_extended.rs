//! Lab RUST-241
//! Split text at the first delimiter.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! split_once returns borrowed text before and after the first delimiter, or
//! None if absent; no new String is required.

fn main() {
    assert_eq!("a=b=c".split_once('='), Some(("a", "b=c")));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
