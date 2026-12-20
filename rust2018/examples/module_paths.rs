//! Lab RUST-010
//!
//! ## Concept and practical context
//!
//! ## Concept and practical context
//! crate:: starts at the current crate root; self:: starts at the current
//! module. pub exposes items subject to visibility of their enclosing modules.
//! Unlike C++ includes, use introduces a name, not textual source.

mod telemetry {
    pub mod sensors {
        pub fn reading() -> i32 {
            42
        }
    }

    pub fn report() -> i32 {
        // Resolve sensors relative to telemetry rather than the crate root.
        use self::sensors::reading;
        reading()
    }
}

fn main() {
    use crate::telemetry::sensors::reading;

    assert_eq!(reading(), 42);
    assert_eq!(telemetry::report(), 42);

    println!("Module path examples passed.");
}

#[cfg(test)]
mod tests {
    #[test]
    fn verify() {
        super::main();
    }
}
