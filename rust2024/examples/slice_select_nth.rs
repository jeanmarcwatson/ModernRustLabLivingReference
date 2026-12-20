//! Lab RUST-232
//! Partition around an order statistic.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! select_nth_unstable places the selected order statistic at its sorted
//! position but does not fully sort either surrounding partition.

fn main() {
    let mut x = [5, 1, 3, 2, 4];
    let (lo, mid, hi) = x.select_nth_unstable(2);
    // Check the observed result against the expected value 3.
    assert_eq!(*mid, 3);
    // Traverses through borrowed elements without consuming the collection.
    assert!(lo.iter().all(|v| *v <= *mid));
    assert!(hi.iter().all(|v| *v >= *mid));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
