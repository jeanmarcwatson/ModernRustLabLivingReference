//! Lab RUST-380
//! Parse an IPv6 socket address.
//! Edition 2024; historical feature baseline not yet verified.
//!
//! ## Concept and practical context
//!
//! SocketAddr combines an IP address and port; IPv6 addresses use brackets in
//! socket-address text. Parsing does not establish a connection.

fn main() {
    // Extracts a successful or present value; panics on Err or None. Here the fixture is expected
    // to succeed; production inputs need deliberate error handling.
    let addr: std::net::SocketAddr = "[::1]:8080".parse().unwrap();
    assert!(addr.is_ipv6());
    // Check the observed result against the expected value 8080.
    assert_eq!(addr.port(), 8080);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
