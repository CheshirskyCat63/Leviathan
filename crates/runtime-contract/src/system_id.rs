//! System identity for contract registry.
//!
//! Minimal identity type for first slice. No complex identity system.

use std::any::TypeId;

/// Unique identifier for a system.
///
/// Combines TypeId (for uniqueness) with a human-readable name.
/// For first slice, this is minimal - no versioning, no namespacing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SystemId {
    /// Type identifier for uniqueness guarantee.
    type_id: TypeId,
    /// Human-readable name for debugging.
    name: &'static str,
}

impl SystemId {
    /// Create a new system identifier.
    ///
    /// # Note
    /// The name should be unique across all systems in the application.
    /// This will be enforced by the registry at registration time.
    pub const fn new(type_id: TypeId, name: &'static str) -> Self {
        Self { type_id, name }
    }

    /// Get the unique type identifier.
    pub const fn type_id(&self) -> TypeId {
        self.type_id
    }

    /// Get the human-readable name.
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

