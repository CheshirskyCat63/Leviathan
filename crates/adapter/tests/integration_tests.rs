//! Integration test demonstrating the host adapter path.
//!
//! This test proves that:
//! - ECR works beyond toy world
//! - Core stays host-agnostic
//! - Narrow access survives real binding

use std::any::TypeId;
use engene_runtime_contract::{AccessDescriptor, Phase, SystemDescriptor, SystemId};
use ecr_host_adapter::{HostAdapter, MockAdapter, HostCapabilities, HostError};

/// Position component for testing.
struct Position;

/// Velocity component for testing.
struct Velocity;

/// CollisionCache component for testing.
struct CollisionCache;

#[test]
fn descriptor_to_adapter_path() {
    // Step 1: Create a system descriptor
    let id = SystemId::new(TypeId::of::<()>(), "physics_system");
    let descriptor = SystemDescriptor::new(
        id,
        Phase::Simulation,
        vec![
            AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity"),
        ],
        vec![
            AccessDescriptor::write(TypeId::of::<Position>(), "Position"),
        ],
        true,  // parallel
        true,  // hot
    );
    
    // Step 2: Create adapter with capabilities
    let mut adapter = MockAdapter::with_storage_capabilities();
    adapter.register_component::<Position>("Position");
    adapter.register_component::<Velocity>("Velocity");
    
    // Step 3: Validate all accesses
    for access in descriptor.reads() {
        adapter.validate_access(access).expect("read access should be valid");
    }
    
    for access in descriptor.writes() {
        adapter.validate_access(access).expect("write access should be valid");
    }
    
    // Step 4: Bind storages
    let read_binding = adapter.bind_storage(&descriptor.reads()[0]).unwrap();
    assert!(read_binding.access.is_read());
    assert_eq!(read_binding.component_name, "Velocity");
    
    let write_binding = adapter.bind_storage(&descriptor.writes()[0]).unwrap();
    assert!(write_binding.access.is_write());
    assert_eq!(write_binding.component_name, "Position");
}

#[test]
fn adapter_rejects_missing_data() {
    let mut adapter = MockAdapter::with_storage_capabilities();
    adapter.register_component::<Position>("Position");
    // Note: Velocity NOT registered
    
    let access = AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity");
    let result = adapter.validate_access(&access);
    
    assert!(matches!(result, Err(HostError::DataNotFound(_))));
}

#[test]
fn adapter_rejects_without_capability() {
    let mut adapter = MockAdapter::new();  // No capabilities
    adapter.register_component::<Position>("Position");
    
    let access = AccessDescriptor::read(TypeId::of::<Position>(), "Position");
    let result = adapter.validate_access(&access);
    
    assert!(matches!(result, Err(HostError::UnsupportedCapability)));
}

#[test]
fn full_ecr_pipeline_with_adapter() {
    // This test demonstrates the complete pipeline:
    // contract → descriptor → adapter → storage binding
    
    // Create registry with systems
    let mut registry = engene_runtime_contract::SystemRegistry::new();
    
    let id = SystemId::new(TypeId::of::<()>(), "physics");
    let descriptor = SystemDescriptor::new(
        id,
        Phase::Simulation,
        vec![
            AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity"),
        ],
        vec![
            AccessDescriptor::write(TypeId::of::<Position>(), "Position"),
        ],
        true,
        true,
    );
    
    registry.register(descriptor).unwrap();
    
    // Create adapter
    let mut adapter = MockAdapter::with_storage_capabilities();
    adapter.register_component::<Position>("Position");
    adapter.register_component::<Velocity>("Velocity");
    
    // Validate all systems in registry can access their components
    for system in registry.iter() {
        for access in system.reads() {
            adapter.validate_access(access).expect(&format!(
                "System {} read access to {} should be valid",
                system.id().name(),
                access.component_name()
            ));
        }
        
        for access in system.writes() {
            adapter.validate_access(access).expect(&format!(
                "System {} write access to {} should be valid",
                system.id().name(),
                access.component_name()
            ));
        }
    }
    
    // All validations passed
    assert_eq!(registry.len(), 1);
}

#[test]
fn adapter_capabilities_are_explicit() {
    // Adapter with only read capability
    let mut read_only = MockAdapter::new();
    read_only.add_capability(HostCapabilities::READ_DATA);
    read_only.register_component::<Position>("Position");
    
    // Read access should succeed
    let read_access = AccessDescriptor::read(TypeId::of::<Position>(), "Position");
    assert!(read_only.validate_access(&read_access).is_ok());
    
    // Write access should fail
    let write_access = AccessDescriptor::write(TypeId::of::<Position>(), "Position");
    assert!(matches!(
        read_only.validate_access(&write_access),
        Err(HostError::UnsupportedCapability)
    ));
}

#[test]
fn no_host_wide_access_escape_hatch() {
    // This test verifies that the adapter does NOT provide
    // a host-wide access escape hatch.
    //
    // The adapter only provides narrow access to specific data types
    // that were explicitly registered and validated.
    
    let mut adapter = MockAdapter::with_storage_capabilities();
    adapter.register_component::<Position>("Position");
    
    // Can access Position
    let pos_access = AccessDescriptor::read(TypeId::of::<Position>(), "Position");
    assert!(adapter.validate_access(&pos_access).is_ok());
    
    // Cannot access Velocity (not registered)
    let vel_access = AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity");
    assert!(adapter.validate_access(&vel_access).is_err());
    
    // Cannot access CollisionCache (not registered)
    let cache_access = AccessDescriptor::write(TypeId::of::<CollisionCache>(), "CollisionCache");
    assert!(adapter.validate_access(&cache_access).is_err());
    
    // This proves there's no host-wide access - only registered data types
}
