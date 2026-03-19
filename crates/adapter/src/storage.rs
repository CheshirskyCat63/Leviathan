//! Storage binding and access types.

use std::any::TypeId;

/// Storage binding token.
///
/// Represents a successful binding to engine storage.
/// This is a capability token, not actual data access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageBinding {
    /// Component type this binding is for.
    pub component_type: TypeId,
    /// Component name for diagnostics.
    pub component_name: String,
    /// Whether this is read or write access.
    pub access: StorageAccess,
}

impl StorageBinding {
    /// Create a new storage binding.
    pub fn new(component_type: TypeId, component_name: String, access: StorageAccess) -> Self {
        Self {
            component_type,
            component_name,
            access,
        }
    }
}

/// Storage access kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StorageAccess {
    /// Read-only access.
    Read,
    /// Read-write access.
    Write,
}

impl StorageAccess {
    /// Check if this is read access.
    pub fn is_read(&self) -> bool {
        matches!(self, StorageAccess::Read)
    }
    
    /// Check if this is write access.
    pub fn is_write(&self) -> bool {
        matches!(self, StorageAccess::Write)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_binding_creation() {
        let binding = StorageBinding::new(
            TypeId::of::<()>(),
            "test".to_string(),
            StorageAccess::Read,
        );
        
        assert_eq!(binding.component_type, TypeId::of::<()>());
        assert_eq!(binding.component_name, "test");
        assert!(binding.access.is_read());
    }

    #[test]
    fn storage_access_checks() {
        assert!(StorageAccess::Read.is_read());
        assert!(!StorageAccess::Read.is_write());
        
        assert!(!StorageAccess::Write.is_read());
        assert!(StorageAccess::Write.is_write());
    }
}
