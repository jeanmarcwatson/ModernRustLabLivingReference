//! Lab RUST-199
//! Build a configured value with chained methods.
//! Feature introduction: Rust 1.0 (provisional); edition 2024.
//!
//! ## Concept and practical context
//!
//! A builder collects configuration before construction, allowing chained
//! methods and a single place for final validation.

fn main() {
    struct Config {
        port: u16,
    }
    impl Config {
        fn port(mut self, port: u16) -> Self {
            self.port = port;
            self
        }
    }
    let config = Config { port: 80 }.port(8080);
    // Check the observed result against the expected value 8080.
    assert_eq!(config.port, 8080);
}

#[test]
// Run the same executable scenario under the Cargo test harness.
fn verify() {
    main();
}
