//! Lab RUST-045
//! Enum variants can carry different data.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! An enum can carry different data in each variant. match selects the active
//! variant and extracts its payload exhaustively. Comparable to a tagged union
//! or std::variant, not a plain C++ enum.

fn main() {
    enum Event {
        Stop,
        Reading(i32),
    }
    fn value(e: Event) -> i32 {
        // Handle both the payload-bearing reading and the stop event.
        match e {
            Event::Stop => 0,
            Event::Reading(n) => n,
        }
    }
    assert_eq!(value(Event::Reading(42)), 42);
    assert_eq!(value(Event::Stop), 0);
}

#[test]
fn verify() {
    main();
}
