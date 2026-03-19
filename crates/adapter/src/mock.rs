//! Mock adapter for testing and demonstration.

use std::any::TypeId;
use std::collections::HashSet;
use engene_runtime_contract::{AccessDescriptor, AccessKind};
use crate::{HostAdapter, HostCapabilities, StorageBinding, StorageAccess, HostError};

/// Mock adapter with configurable capabilities.
///
/// This adapter simulates a real host for testing purposes.
/// It can be configured with specific data types and capabilities.
pub struct MockAdapter {
    /// Available capabilities.
    capabilities: HostCapabilities,
    /// Registered data types.
    data_types: HashSet<TypeId>,
    /// Data names for diagnostics.
    data_names: std::collections::HashMap<TypeId, String>,
}

impl MockAdapter {
    /// Create a new mock adapter with no capabilities.
    pub fn new() -> Self {
        Self {
            capabilities: HostCapabilities::empty(),
            data_types: HashSet::new(),
            data_names: std::collections::HashMap::new(),
        }
    }
    
    /// Create a mock adapter with read/write capabilities.
    pub fn with_storage_capabilities() -> Self {
        Self {
            capabilities: HostCapabilities::READ_DATA | HostCapabilities::WRITE_DATA,
            data_types: HashSet::new(),
            data_names: std::collections::HashMap::new(),
        }
    }
    
    /// Register a data type.
    pub fn register_component<T: 'static>(&mut self, name: &str) {
        let type_id = TypeId::of::<T>();
        self.data_types.insert(type_id);
        self.data_names.insert(type_id, name.to_string());
    }
    
    /// Add a capability.
    pub fn add_capability(&mut self, cap: HostCapabilities) {
        self.capabilities |= cap;
    }
}

impl Default for MockAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl HostAdapter for MockAdapter {
    fn capabilities(&self) -> HostCapabilities {
        self.capabilities
    }
    
    fn has_data(&self, type_id: TypeId) -> bool {
        self.data_types.contains(&type_id)
    }
    
    fn data_name(&self, type_id: TypeId) -> Option<&str> {
        self.data_names.get(&type_id).map(|s| s.as_str())
    }
    
    fn bind_storage(&mut self, access: &AccessDescriptor) -> Result<StorageBinding, HostError> {
        // Check capability
        let required_cap = match access.access_kind() {
            AccessKind::Read => HostCapabilities::READ_DATA,
            AccessKind::Write => HostCapabilities::WRITE_DATA,
        };
        
        if !self.capabilities.contains(required_cap) {
            return Err(HostError::UnsupportedCapability);
        }
        
        // Check data exists
        if !self.has_data(access.component_type()) {
            return Err(HostError::DataNotFound(
                access.component_name().to_string()
            ));
        }
        
        // Create binding
        let storage_access = match access.access_kind() {
            AccessKind::Read => StorageAccess::Read,
            AccessKind::Write => StorageAccess::Write,
        };
        
        Ok(StorageBinding::new(
            access.component_type(),
            access.component_name().to_string(),
            storage_access,
        ))
    }
    
    fn validate_access(&self, access: &AccessDescriptor) -> Result<(), HostError> {
        // Check capability
        let required_cap = match access.access_kind() {
            AccessKind::Read => HostCapabilities::READ_DATA,
            AccessKind::Write => HostCapabilities::WRITE_DATA,
        };
        
        if !self.capabilities.contains(required_cap) {
            return Err(HostError::UnsupportedCapability);
        }
        
        // Check data exists
        if !self.has_data(access.component_type()) {
            return Err(HostError::DataNotFound(
                access.component_name().to_string()
            ));
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Position;
    struct Velocity;

    #[test]
    fn mock_adapter_starts_empty() {
        let adapter = MockAdapter::new();
        assert!(adapter.capabilities().is_empty());
    }

    #[test]
    fn mock_adapter_can_register_data() {
        let mut adapter = MockAdapter::with_storage_capabilities();
        adapter.register_component::<Position>("Position");
        
        assert!(adapter.has_data(TypeId::of::<Position>()));
        assert!(!adapter.has_data(TypeId::of::<Velocity>()));
    }

    #[test]
    fn mock_adapter_validates_access() {
        let mut adapter = MockAdapter::with_storage_capabilities();
        adapter.register_component::<Position>("Position");
        
        let read_access = AccessDescriptor::read(TypeId::of::<Position>(), "Position");
        assert!(adapter.validate_access(&read_access).is_ok());
        
        let write_access = AccessDescriptor::write(TypeId::of::<Position>(), "Position");
        assert!(adapter.validate_access(&write_access).is_ok());
    }

    #[test]
    fn mock_adapter_rejects_missing_data() {
        let adapter = MockAdapter::with_storage_capabilities();
        
        let access = AccessDescriptor::read(TypeId::of::<Position>(), "Position");
        let result = adapter.validate_access(&access);
        
        assert!(matches!(result, Err(HostError::DataNotFound(_))));
    }

    #[test]
    fn mock_adapter_rejects_without_capability() {
        let mut adapter = MockAdapter::new();
        adapter.register_component::<Position>("Position");
        
        let access = AccessDescriptor::read(TypeId::of::<Position>(), "Position");
        let result = adapter.validate_access(&access);
        
        assert!(matches!(result, Err(HostError::UnsupportedCapability)));
    }

    #[test]
    fn mock_adapter_binds_storage() {
        let mut adapter = MockAdapter::with_storage_capabilities();
        adapter.register_component::<Position>("Position");
        
        let access = AccessDescriptor::write(TypeId::of::<Position>(), "Position");
        let binding = adapter.bind_storage(&access).unwrap();
        
        assert_eq!(binding.component_name, "Position");
        assert!(binding.access.is_write());
    }
}
