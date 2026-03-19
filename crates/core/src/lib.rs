//! Leviathan Core
//!
//! Platform foundation and shared utilities.

/// Platform version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Platform name
pub const NAME: &str = "Leviathan";

/// Platform metadata
pub mod meta {
    use super::*;
    
    /// Get platform info
    pub fn info() -> String {
        format!("{} v{}", NAME, VERSION)
    }
}

/// Error types
pub mod error;

/// Logging utilities
pub mod log;

/// Platform initialization
pub mod init;

// Re-exports
pub use error::{Error, Result};
