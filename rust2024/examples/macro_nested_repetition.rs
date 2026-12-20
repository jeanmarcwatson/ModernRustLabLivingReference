//! Lab RUST-364
//! Generate nested arrays using repetitions.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Macro repetitions expand captured syntax at compile time. Separators and
//! nesting must match the repetition structure in the matcher.

fn main() {
    macro_rules! matrix {($( [$($x:expr),+] ),+)=>{[$([$($x),+]),+]};}
    let m = matrix!([1, 2], [3, 4]);
    assert_eq!(m, [[1, 2], [3, 4]]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
