//! rdk-ai-core - Library for RDK OS
//! M014/M015: policy engine, tool broker, execution supervisor
//!
//! This crate provides:
//! - Policy evaluation and rules
//! - Tool broker for operation validation
//! - Execution supervisor for approved operations
//! - AI provider integration schema

mod policy;

/// Private initialization function.
fn _private_init() {}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}