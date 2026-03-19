//! Access descriptors for system contracts.
//!
//! Minimal access specification for first slice.
//! Only read/write distinction, no complex access patterns.

use std::any::TypeId;

/// Kind of access to component storage.
///
/// For first slice, only two access kinds:
/// - Read: immutable access to storage
/// - Write: mutable access to storage
///
/// No exclusive access, no atomic access, no custom access patterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AccessKind {
    /// Read-only access to component storage.
    /// Multiple systems can read simultaneously.
    Read,
    
    /// Write access to component storage.
    /// Only one system can write at a time.
    Write,
}

/// Descriptor for a single access pattern.
///
/// Describes what component and what kind of access
/// a system requires.
///
/// # First Slice Scope
/// - Only component type and access kind
/// - No optional access
/// - No conditional access
/// - No access metadata
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AccessDescriptor {
    /// The type identifier of the component being accessed.
    component_type: TypeId,
    
    /// Human-readable name of the component for debugging.
    component_name: &'static str,
    
    /// The kind of access required.
    access_kind: AccessKind,
}

impl AccessDescriptor {
    /// Create a new access descriptor.
    pub const fn new(
        component_type: TypeId,
        component_name: &'static str,
        access_kind: AccessKind,
    ) -> Self {
        Self {
            component_type,
            component_name,
            access_kind,
        }
    }
    
    /// Create a read access descriptor.
    pub const fn read(component_type: TypeId, component_name: &'static str) -> Self {
        Self::new(component_type, component_name, AccessKind::Read)
    }
    
    /// Create a write access descriptor.
    pub const fn write(component_type: TypeId, component_name: &'static str) -> Self {
        Self::new(component_type, component_name, AccessKind::Write)
    }
    
    /// Get the component type identifier.
    pub const fn component_type(&self) -> TypeId {
        self.component_type
    }
    
    /// Get the component name.
    pub const fn component_name(&self) -> &'static str {
        self.component_name
    }
    
    /// Get the access kind.
    pub const fn access_kind(&self) -> AccessKind {
        self.access_kind
    }
    
    /// Check if this is a read access.
    pub const fn is_read(&self) -> bool {
        matches!(self.access_kind, AccessKind::Read)
    }
    
    /// Check if this is a write access.
    pub const fn is_write(&self) -> bool {
        matches!(self.access_kind, AccessKind::Write)
    }
}

impl PartialOrd for AccessDescriptor {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for AccessDescriptor {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Order by component type, then by access kind for determinism
        match self.component_type.cmp(&other.component_type) {
            std::cmp::Ordering::Equal => self.access_kind.cmp(&other.access_kind),
            ord => ord,
        }
    }
}
