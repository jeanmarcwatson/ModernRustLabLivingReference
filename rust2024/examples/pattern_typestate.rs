//! Lab RUST-296
//! Encode a state transition in the type system.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! Distinct state types expose only operations valid in that state; consuming
//! transitions prevent reuse of the previous state binding.

fn main() {
    struct Closed;
    struct Open;
    struct Door<S>(S);
    impl Door<Closed> {
        fn open(self) -> Door<Open> {
            Door(Open)
        }
    }
    impl Door<Open> {
        fn close(self) -> Door<Closed> {
            Door(Closed)
        }
    }
    let _: Door<Closed> = Door(Closed).open().close();
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
