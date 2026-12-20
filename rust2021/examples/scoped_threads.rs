//! Lab RUST-014
//! Scoped threads can borrow local data.
//! Feature baseline: Rust 1.63; edition 2021.
//!
//! ## Concept and practical context
//! Scoped threads may borrow local data because the scope waits for its workers
//! before returning. Unlike ordinary spawn, captures need not be static. Useful
//! for parallel work on borrowed slices.

fn main() {
    let values = [1, 2, 3];
    std::thread::scope(|s| {
        // Borrow values directly; the scope guarantees the worker cannot outlive them.
        let worker = s.spawn(|| values.iter().sum::<i32>());
        assert_eq!(worker.join().unwrap(), 6);
    });
}

#[test]
fn verify() {
    main();
}
