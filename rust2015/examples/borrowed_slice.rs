//! Lab RUST-037
//! A borrowed slice avoids copying elements.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! A borrowed slice parameter accepts arrays of different lengths and vector
//! slices without taking ownership. The loop pattern copies each i32 out of its
//! shared reference.

fn main() {
    fn total(values: &[i32]) -> i32 {
        let mut sum = 0;
        // Destructure the reference to obtain a Copy integer for accumulation.
        for &value in values {
            sum += value;
        }
        sum
    }
    let values = [1, 2, 3];
    assert_eq!(total(&values), 6);
    assert_eq!(values[0], 1);
    assert_eq!(total(&[]), 0);
    assert_eq!(total(&[4, 5]), 9);
}

#[test]
fn verify() {
    main();
}
