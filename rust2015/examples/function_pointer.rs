//! Lab RUST-032
//! A function pointer can be passed as a value.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A fn pointer identifies a callable with a fixed signature and no captured
//! environment. Function items coerce to fn pointers. Compare C++ function
//! pointers; capturing closures need a different abstraction.

fn main() {
    fn double(n: i32) -> i32 {
        n * 2
    }
    // Accept any compatible function pointer and invoke it with n.
    fn apply(f: fn(i32) -> i32, n: i32) -> i32 {
        f(n)
    }
    assert_eq!(apply(double, 21), 42);
}

#[test]
fn verify() {
    main();
}
