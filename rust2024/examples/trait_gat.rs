//! Lab RUST-256
//! Associate a borrowing type with a lifetime.
//! Edition 2024; feature introduction pending verification.
//!
//! ## Concept and practical context
//!
//! A generic associated type can depend on a lifetime, allowing an
//! implementation to describe output that borrows from its input or receiver.

fn main() {
    trait View {
        type Output<'a>
        where
            Self: 'a;
        fn view(&self) -> Self::Output<'_>;
    }
    impl View for String {
        type Output<'a> = &'a str;
        fn view(&self) -> &str {
            self.as_str()
        }
    }
    let x = String::from("abc");
    // Check the observed result against the expected value "abc".
    assert_eq!(x.view(), "abc");
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
