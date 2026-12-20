//! Lab RUST-263
//! Compare enum variants independently of payload.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! discriminant identifies an enum variant without comparing its payload; it is
//! not a portable numeric tag.

fn main() {
    enum State {
        Ready(i32),
        Idle,
    }
    let a = State::Ready(1);
    let b = State::Ready(2);
    assert_eq!(std::mem::discriminant(&a), std::mem::discriminant(&b));
    assert_ne!(
        std::mem::discriminant(&a),
        std::mem::discriminant(&State::Idle)
    );
    if let State::Ready(v) = a {
        // Check the observed result against the expected value 1.
        assert_eq!(v, 1);
    }
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
