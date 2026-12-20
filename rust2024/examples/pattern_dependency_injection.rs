//! Lab RUST-300
//! Inject a dependency through a trait bound.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Accepting a dependency through a trait bound separates policy from
//! implementation and permits test substitutes without global state.

fn main() {
    trait Clock {
        fn now(&self) -> u64;
    }
    struct Fixed(u64);
    impl Clock for Fixed {
        fn now(&self) -> u64 {
            self.0
        }
    }
    fn expired(c: &impl Clock, deadline: u64) -> bool {
        c.now() >= deadline
    }
    assert!(expired(&Fixed(10), 9));
    assert!(!expired(&Fixed(8), 9));
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
