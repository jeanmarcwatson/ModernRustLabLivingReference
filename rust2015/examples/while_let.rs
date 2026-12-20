//! Lab RUST-048
//! While let repeats while a pattern matches.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! while let repeatedly evaluates an expression and continues only while its
//! pattern matches. Vec::pop returns None when empty, making it a natural
//! stack-draining loop.

fn main() {
    let mut stack = vec![1, 2, 3];
    let mut sum = 0;
    // Remove one owned element per iteration until the stack is empty.
    while let Some(n) = stack.pop() {
        sum += n;
    }
    assert_eq!(sum, 6);
    assert!(stack.is_empty());
}

#[test]
fn verify() {
    main();
}
