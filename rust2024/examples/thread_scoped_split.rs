//! Lab RUST-321
//! Mutate disjoint slices concurrently using scoped threads.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! Scoped threads can borrow local data because they join before the scope
//! exits. Splitting the slice establishes disjoint mutable regions.

fn main() {
    let mut data = [1, 2, 3, 4];
    // Creates disjoint mutable slices, allowing simultaneous exclusive access to nonoverlapping
    // regions.
    let (a, b) = data.split_at_mut(2);
    std::thread::scope(|s| {
        s.spawn(|| a.reverse());
        s.spawn(|| b.reverse());
    });
    assert_eq!(data, [2, 1, 4, 3]);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
