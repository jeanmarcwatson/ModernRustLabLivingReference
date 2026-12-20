//! Lab RUST-153
//! Exchange two mutable values.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! swap exchanges two initialized values through exclusive references without
//! requiring Clone or Default.

fn main() {
    let mut a = 1;
    let mut b = 2;
    std::mem::swap(&mut a, &mut b);
    assert_eq!((a, b), (2, 1));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
