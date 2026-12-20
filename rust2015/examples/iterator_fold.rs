//! Lab RUST-069
//! Fold accumulates an explicit state.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! fold consumes an iterator by repeatedly passing an accumulator and the next
//! item to a closure. The accumulator can be an owned String, not just a
//! number.

fn main() {
    let text = ["a", "b"].iter().fold(String::new(), |mut s, part| {
        // Append the next borrowed fragment to the owned accumulator.
        s.push_str(part);
        s
    });
    assert_eq!(text, "ab");
}

#[test]
fn verify() {
    main();
}
