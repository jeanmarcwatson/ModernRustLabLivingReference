//! Lab RUST-389
//! Notify registered callbacks of an event.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Observers register callbacks that receive events; the publisher need not
//! know their concrete types. Callback ownership and mutation determine
//! registration design.

fn main() {
    fn notify(callbacks: &mut [&mut dyn FnMut(i32)], value: i32) {
        for callback in callbacks {
            callback(value);
        }
    }
    let mut a = 0;
    let mut b = 0;
    notify(&mut [&mut |x| a = x, &mut |x| b = x * 2], 3);
    assert_eq!((a, b), (3, 6));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
