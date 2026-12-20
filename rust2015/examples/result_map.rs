//! Lab RUST-079
//! Result map preserves errors.
//! Feature baseline: Rust 1.0; edition 2015.
//!
//! ## Concept and practical context
//! Result::map transforms Ok while preserving Err and its error type. It does
//! not recover from failure; map_err handles error transformation.

fn main() {
    fn double(r: Result<i32, &str>) -> Result<i32, &str> {
        // Double the success value without modifying the error path.
        r.map(|n| n * 2)
    }
    assert_eq!(double(Ok(3)), Ok(6));
    assert_eq!(double(Err("bad")), Err("bad"));
}

#[test]
fn verify() {
    main();
}
