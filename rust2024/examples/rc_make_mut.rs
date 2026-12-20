//! Lab RUST-154
//! Clone shared data on mutation.
//! Feature introduction: Rust 1.4 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Rc::make_mut provides mutable access, cloning the payload if other strong
//! owners exist. Rc is intended for single-threaded sharing.

fn main() {
    let a = std::rc::Rc::new(vec![1]);
    // Explicitly requests duplication according to the type’s Clone implementation; cloning a
    // smart pointer may share rather than duplicate its allocation.
    let mut b = a.clone();
    std::rc::Rc::make_mut(&mut b).push(2);
    assert_eq!(&*a, &[1]);
    assert_eq!(&*b, &[1, 2]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
