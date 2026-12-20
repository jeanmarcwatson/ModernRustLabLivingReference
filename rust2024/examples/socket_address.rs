//! Lab RUST-175
//! Parse an address and port.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! SocketAddr combines an IP address and port; IPv6 addresses use brackets in
//! socket-address text. Parsing does not establish a connection.

fn main() {
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let addr: std::net::SocketAddr = "127.0.0.1:8080".parse().unwrap();
    // Check the observed result against the expected value 8080.
    assert_eq!(addr.port(), 8080);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
