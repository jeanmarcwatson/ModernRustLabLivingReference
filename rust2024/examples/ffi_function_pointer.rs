//! Lab RUST-373
//! Call a function through a C ABI pointer.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! An extern C function pointer uses the C calling convention. The signature
//! and ABI must match the actual target function.

fn main() {
    extern "C" fn add(a: i32, b: i32) -> i32 {
        a + b
    }
    let callback: extern "C" fn(i32, i32) -> i32 = add;
    // Check the observed result against the expected value 5.
    assert_eq!(callback(2, 3), 5);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
