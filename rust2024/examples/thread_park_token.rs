//! Lab RUST-280
//! Deliver an unpark token before parking.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! unpark supplies a token that a later park can consume; tokens do not
//! accumulate. Real waiting loops must tolerate spurious returns.

fn main() {
    let t = std::thread::spawn(|| {
        std::thread::current().unpark();
        std::thread::park();
        7
    });
    // Check the observed result against the expected value 7.
    assert_eq!(t.join().expect("join"), 7);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
