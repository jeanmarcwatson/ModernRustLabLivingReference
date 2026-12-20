//! Lab RUST-029
//! Break can return a value from a loop.
//! Feature baseline: Rust 1.19; edition 2015.
//!
//! ## Concept and practical context
//! loop repeats until control leaves it; break can carry a value that becomes
//! the loop expression result. Unlike while and for, loop supports this value-
//! producing break.

fn main() {
    let mut n = 0;
    let result = loop {
        n += 1;
        if n == 3 {
            // Terminate the loop and return the computed value to result.
            break n * 2;
        }
    };
    assert_eq!(result, 6);
}

#[test]
fn verify() {
    main();
}
