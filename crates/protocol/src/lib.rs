//! Leviathan Protocol
//!
//! Contract definitions for all Leviathan interactions.

use std::fmt;

/// Semantic version
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SemanticVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl SemanticVersion {
    pub fn new(major: u32, minor: u32, patch: u32) -> Self {
        Self { major, minor, patch }
    }
}

impl fmt::Display for SemanticVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Protocol identity
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProtocolIdentity {
    pub namespace: String,
    pub name: String,
}

impl ProtocolIdentity {
    pub fn new(namespace: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            namespace: namespace.into(),
            name: name.into(),
        }
    }
}

/// Protocol category
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Command,
    Query,
    Event,
    Stream,
}

/// Protocol definition
pub trait Protocol {
    fn identity() -> ProtocolIdentity;
    fn version() -> SemanticVersion;
    fn category() -> Category;
}

/// Protocol registry
pub struct ProtocolRegistry {
    // TODO: Implement registry
}

impl ProtocolRegistry {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for ProtocolRegistry {
    fn default() -> Self {
        Self::new()
    }
}
