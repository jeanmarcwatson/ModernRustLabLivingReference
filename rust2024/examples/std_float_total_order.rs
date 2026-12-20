//! Lab RUST-382
//! Sort floating-point values with a total order.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! total_cmp provides a total ordering for floating-point values, including
//! NaNs and signed zeros, unlike partial_cmp.

fn main() {
    let mut values = [3.0_f64, -0.0, 0.0, -2.0];
    values.sort_by(f64::total_cmp);
    assert_eq!(values, [-2.0, -0.0, 0.0, 3.0]);
    assert!(values[1].is_sign_negative());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
