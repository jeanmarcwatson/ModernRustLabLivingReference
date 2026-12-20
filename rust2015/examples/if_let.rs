//! Lab RUST-047
//! If let handles one pattern concisely.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! if let handles one pattern without requiring an exhaustive match. Here None
//! is intentionally ignored while Some(0) is a valid reading, not absence.

fn main() {
    fn record(reading: Option<i32>, readings: &mut Vec<i32>) {
        // Append only present readings; zero is preserved as data.
        if let Some(value) = reading {
            readings.push(value);
        }
    }

    let mut readings = Vec::new();
    record(Some(7), &mut readings);
    record(None, &mut readings);
    record(Some(0), &mut readings);
    assert_eq!(readings, vec![7, 0]);
}

#[test]
fn verify() {
    main();
}
