//! Lab RUST-286
//! Generate a named function.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! An ident fragment captures a name that expansion can use to declare a
//! function; the generated item is checked like ordinary Rust code.

fn main() {
    macro_rules! make {
        ($name:ident, $value:expr) => {
            fn $name() -> i32 {
                $value
            }
        };
    }
    make!(answer, 42);
    // Check the observed result against the expected value 42.
    assert_eq!(answer(), 42);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
