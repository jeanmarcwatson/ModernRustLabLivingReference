//! Lab RUST-013
//! Exit early on a failed pattern.
//! Feature baseline: Rust 1.65; edition 2021.
//!
//! ## Concept and practical context
//! let-else binds a successful pattern in the surrounding scope; the else
//! branch must diverge, here by returning. Useful for early validation without
//! nesting.

fn main() {
    fn read(s: &str) -> i32 {
        // Extract the parsed integer or leave the function with the fallback.
        let Ok(n) = s.parse::<i32>() else {
            return 0;
        };
        n
    }
    assert_eq!(read("12"), 12);
    assert_eq!(read("bad"), 0);
}

#[test]
fn verify() {
    main();
}
