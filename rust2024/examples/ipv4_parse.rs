//! Lab RUST-174
//! Parse a network address without network access.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! Parsing an IPv4 address validates textual octets without performing DNS
//! resolution or network I/O.

fn main() {
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let ip: std::net::Ipv4Addr = "127.0.0.1".parse().unwrap();
    assert!(ip.is_loopback());
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
