//! Lab RUST-363
//! Accept a block fragment.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! A block fragment captures a braced block, including its statements and
//! optional tail expression.

fn main() {
    macro_rules! twice {($body:block)=>{{ $body $body }}}
    let mut n = 0;
    twice!({
        n += 1;
    });
    // Check the observed result against the expected value 2.
    assert_eq!(n, 2);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
