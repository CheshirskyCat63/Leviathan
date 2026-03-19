//! System registry for contract management.
//!
//! Minimal registry for storing and querying system descriptors.
//! No global state, no auto-registration, deterministic iteration.

use std::collections::HashMap;
use crate::{SystemDescriptor, SystemId};

/// Error types for registry operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// A system with this ID is already registered.
    DuplicateId(SystemId),
}

impl std::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegistryError::DuplicateId(id) => {
                write!(f, "Duplicate system ID: {}", id.name())
            }
        }
    }
}

impl std::error::Error for RegistryError {}

/// Registry for system descriptors.
///
/// Stores system descriptors and provides lookup by ID.
/// Iteration order is deterministic: registration order.
///
/// # First Slice Scope
/// - Manual registration only
/// - No auto-registration
/// - No global singleton
/// - No dynamic loading
/// - No serialization
///
/// # Determinism
/// Iteration order is guaranteed to be registration order.
/// This is critical for reproducible schedule building.
#[derive(Debug, Clone)]
pub struct SystemRegistry {
    /// Descriptors in registration order.
    descriptors: Vec<SystemDescriptor>,
    
    /// Index for O(1) lookup by ID.
    /// Maps SystemId to index in descriptors vector.
    id_index: HashMap<SystemId, usize>,
}

impl SystemRegistry {
    /// Create a new empty registry.
    pub fn new() -> Self {
        Self {
            descriptors: Vec::new(),
            id_index: HashMap::new(),
        }
    }
    
    /// Create a new empty registry with pre-allocated capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            descriptors: Vec::with_capacity(capacity),
            id_index: HashMap::with_capacity(capacity),
        }
    }
    
    /// Register a system descriptor.
    ///
    /// # Errors
    /// Returns `RegistryError::DuplicateId` if a system with the same ID
    /// is already registered.
    ///
    /// # Example
    /// ```ignore
    /// let mut registry = SystemRegistry::new();
    /// registry.register(descriptor)?;
    /// ```
    pub fn register(&mut self, descriptor: SystemDescriptor) -> Result<(), RegistryError> {
        let id = descriptor.id();
        
        if self.id_index.contains_key(&id) {
            return Err(RegistryError::DuplicateId(id));
        }
        
        let index = self.descriptors.len();
        self.descriptors.push(descriptor);
        self.id_index.insert(id, index);
        
        Ok(())
    }
    
    /// Get the number of registered systems.
    pub fn len(&self) -> usize {
        self.descriptors.len()
    }
    
    /// Check if the registry is empty.
    pub fn is_empty(&self) -> bool {
        self.descriptors.is_empty()
    }
    
    /// Iterate over all descriptors in registration order.
    pub fn iter(&self) -> impl Iterator<Item = &SystemDescriptor> {
        self.descriptors.iter()
    }
    
    /// Find a descriptor by ID.
    pub fn find(&self, id: SystemId) -> Option<&SystemDescriptor> {
        self.id_index.get(&id).map(|&index| &self.descriptors[index])
    }
    
    /// Check if a system with the given ID is registered.
    pub fn contains(&self, id: SystemId) -> bool {
        self.id_index.contains_key(&id)
    }
    
    /// Get all descriptors as a slice.
    pub fn as_slice(&self) -> &[SystemDescriptor] {
        &self.descriptors
    }
}

impl Default for SystemRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Builder for creating registries with multiple systems.
///
/// Provides a fluent API for batch registration.
/// Useful for static initialization.
#[derive(Debug)]
pub struct RegistryBuilder {
    registry: SystemRegistry,
}

impl RegistryBuilder {
    /// Create a new builder.
    pub fn new() -> Self {
        Self {
            registry: SystemRegistry::new(),
        }
    }
    
    /// Create a new builder with pre-allocated capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            registry: SystemRegistry::with_capacity(capacity),
        }
    }
    
    /// Add a system descriptor.
    ///
    /// # Panics
    /// Panics if a system with the same ID is already registered.
    pub fn with(mut self, descriptor: SystemDescriptor) -> Self {
        self.registry.register(descriptor)
            .expect("Duplicate system ID in builder");
        self
    }
    
    /// Build the registry.
    pub fn build(self) -> SystemRegistry {
        self.registry
    }
}

impl Default for RegistryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AccessDescriptor, Phase};
    use std::any::TypeId;

    fn test_descriptor(name: &'static str) -> SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false)
    }

    #[test]
    fn registry_starts_empty() {
        let registry = SystemRegistry::new();
        assert!(registry.is_empty());
        assert_eq!(registry.len(), 0);
    }

    #[test]
    fn registry_register_adds_system() {
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor("test")).unwrap();
        
        assert!(!registry.is_empty());
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn registry_rejects_duplicate() {
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor("test")).unwrap();
        
        let result = registry.register(test_descriptor("test"));
        assert!(result.is_err());
    }

    #[test]
    fn registry_find_returns_descriptor() {
        let mut registry = SystemRegistry::new();
        let desc = test_descriptor("test");
        let id = desc.id();
        registry.register(desc).unwrap();
        
        let found = registry.find(id);
        assert!(found.is_some());
    }

    #[test]
    fn registry_iter_returns_all() {
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor("a")).unwrap();
        registry.register(test_descriptor("b")).unwrap();
        
        let count = registry.iter().count();
        assert_eq!(count, 2);
    }

    // ============================================================
    // Performance-Aware Tests
    // ============================================================

    #[test]
    fn l0_kernel_registry_registration_is_constant_time() {
        let mut registry = SystemRegistry::new();
        let mut times = Vec::new();
        
        for i in 0..100 {
            let id = SystemId::new(TypeId::of::<()>(), Box::leak(format!("sys_{}", i).into_boxed_str()));
            let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
            
            let start = std::time::Instant::now();
            registry.register(desc).unwrap();
            times.push(start.elapsed().as_nanos());
        }
        
        let first_10_avg: u128 = times[..10].iter().sum::<u128>() / 10;
        let last_10_avg: u128 = times[90..].iter().sum::<u128>() / 10;
        
        assert!(
            last_10_avg < first_10_avg * 5,
            "Registration time growing: first_avg={}ns, last_avg={}ns",
            first_10_avg, last_10_avg
        );
    }

    #[test]
    fn l0_kernel_registry_iteration_is_fast() {
        let mut registry = SystemRegistry::new();
        
        for i in 0..100 {
            let id = SystemId::new(TypeId::of::<()>(), Box::leak(format!("sys_{}", i).into_boxed_str()));
            let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
            registry.register(desc).unwrap();
        }
        
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let _count = registry.iter().count();
        }
        let elapsed = start.elapsed();
        
        assert!(
            elapsed < std::time::Duration::from_millis(10),
            "Iteration too slow: {:?}",
            elapsed
        );
    }

    #[test]
    fn l0_kernel_registry_find_is_constant_time() {
        let mut registry = SystemRegistry::new();
        let mut ids = Vec::new();
        
        for i in 0..100 {
            let id = SystemId::new(TypeId::of::<()>(), Box::leak(format!("sys_{}", i).into_boxed_str()));
            let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
            ids.push(id);
            registry.register(desc).unwrap();
        }
        
        // Find first, middle, last
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let _ = registry.find(ids[0]);
            let _ = registry.find(ids[50]);
            let _ = registry.find(ids[99]);
        }
        let elapsed = start.elapsed();
        
        // 3000 finds should be < 1ms
        assert!(
            elapsed < std::time::Duration::from_millis(1),
            "Find too slow: {:?}",
            elapsed
        );
    }
}
