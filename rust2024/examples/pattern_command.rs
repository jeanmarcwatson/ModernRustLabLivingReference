//! Lab RUST-298
//! Represent operations as enum values.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! An enum represents a closed set of commands with variant-specific data;
//! exhaustive matching handles each operation explicitly.

fn main() {
    enum Command {
        Add(i32),
        Reset,
    }
    fn apply(x: &mut i32, c: Command) {
        match c {
            Command::Add(v) => *x += v,
            Command::Reset => *x = 0,
        }
    }
    let mut x = 0;
    apply(&mut x, Command::Add(7));
    // Check the observed result against the expected value 7.
    assert_eq!(x, 7);
    apply(&mut x, Command::Reset);
    // Check the observed result against the expected value 0.
    assert_eq!(x, 0);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
