//! ENGENE Contract Runtime - Contract Type Kernel
//!
//! Minimal type definitions for system contracts.
//! This crate provides the foundational types for the ECR contract system.
//!
//! # First Slice Scope
//! This crate implements Stage A1 of the first vertical slice:
//! - Phase: Execution phase enumeration
//! - SystemId: System identity type
//! - AccessKind: Read/Write access kind
//! - AccessDescriptor: Single access pattern
//! - SystemDescriptor: Complete system contract
//!
//! # Out of Scope (Deferred)
//! - Registry (Stage A2)
//! - Proc macros (Stage A3)
//! - Views (Stage B)
//! - Scheduler (Stage C)
//! - Telemetry (Stage D)
//!
//! # Design Principles
//! - Minimal: Only what's needed for first slice
//! - No dependencies: Standalone crate
//! - No speculation: No extensibility layers
//! - Explicit: All invariants documented
//!
//! # Unsafe Policy (ECR_09)
//! This crate is safe-by-default. No unsafe code is allowed.
//! See `unsafe_policy` module for details.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

mod system_id;
mod phase;
mod access;
mod descriptor;
mod registry;
pub mod unsafe_policy;

pub use system_id::SystemId;
pub use phase::Phase;
pub use access::{AccessKind, AccessDescriptor};
pub use descriptor::SystemDescriptor;
pub use registry::{SystemRegistry, RegistryBuilder, RegistryError};

#[cfg(test)]
mod tests {
    use super::*;
    use std::any::TypeId;

    /// Test struct for component type simulation.
    struct Position;
    
    /// Test struct for component type simulation.
    struct Velocity;
    
    /// Test struct for component type simulation.
    struct CollisionCache;

    #[test]
    fn phase_ordering() {
        // Phases have defined ordering
        assert!(Phase::PreUpdate < Phase::Update);
        assert!(Phase::Update < Phase::PostUpdate);
        assert!(Phase::PostUpdate < Phase::Simulation);
        assert!(Phase::Simulation < Phase::Render);
    }

    #[test]
    fn access_descriptor_creation() {
        let read_pos = AccessDescriptor::read(
            TypeId::of::<Position>(),
            "Position"
        );
        
        assert!(read_pos.is_read());
        assert!(!read_pos.is_write());
        assert_eq!(read_pos.component_name(), "Position");
    }

    #[test]
    fn system_descriptor_minimal() {
        let id = SystemId::new(TypeId::of::<()>(), "test_system");
        
        let descriptor = SystemDescriptor::new(
            id,
            Phase::Simulation,
            vec![
                AccessDescriptor::read(TypeId::of::<Position>(), "Position"),
                AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity"),
            ],
            vec![
                AccessDescriptor::write(TypeId::of::<CollisionCache>(), "CollisionCache"),
            ],
            true,  // parallel
            true,  // hot
        );
        
        assert_eq!(descriptor.id().name(), "test_system");
        assert_eq!(descriptor.phase(), Phase::Simulation);
        assert_eq!(descriptor.reads().len(), 2);
        assert_eq!(descriptor.writes().len(), 1);
        assert!(descriptor.is_parallel());
        assert!(descriptor.is_hot());
        assert_eq!(descriptor.access_count(), 3);
    }

    #[test]
    #[should_panic(expected = "redundant read/write")]
    fn system_descriptor_rejects_redundant_access() {
        let id = SystemId::new(TypeId::of::<()>(), "bad_system");
        
        // This should panic - same component in both reads and writes
        SystemDescriptor::new(
            id,
            Phase::Update,
            vec![
                AccessDescriptor::read(TypeId::of::<Position>(), "Position"),
            ],
            vec![
                AccessDescriptor::write(TypeId::of::<Position>(), "Position"),
            ],
            true,
            false,
        );
    }

    #[test]
    fn system_descriptor_access_checks() {
        let id = SystemId::new(TypeId::of::<()>(), "physics");
        
        let descriptor = SystemDescriptor::new(
            id,
            Phase::Simulation,
            vec![
                AccessDescriptor::read(TypeId::of::<Position>(), "Position"),
            ],
            vec![
                AccessDescriptor::write(TypeId::of::<Velocity>(), "Velocity"),
            ],
            true,
            true,
        );
        
        assert!(descriptor.accesses_component(TypeId::of::<Position>()));
        assert!(descriptor.accesses_component(TypeId::of::<Velocity>()));
        assert!(descriptor.reads_component(TypeId::of::<Position>()));
        assert!(!descriptor.writes_component(TypeId::of::<Position>()));
        assert!(descriptor.writes_component(TypeId::of::<Velocity>()));
        assert!(!descriptor.reads_component(TypeId::of::<Velocity>()));
    }

    #[test]
    fn registry_accepts_unique_systems() {
        let mut registry = SystemRegistry::new();
        
        let id1 = SystemId::new(TypeId::of::<()>(), "system_1");
        let desc1 = SystemDescriptor::new(
            id1, Phase::Update, vec![], vec![], false, false,
        );
        
        let id2 = SystemId::new(TypeId::of::<&()>(), "system_2");
        let desc2 = SystemDescriptor::new(
            id2, Phase::Update, vec![], vec![], false, false,
        );
        
        assert!(registry.register(desc1).is_ok());
        assert!(registry.register(desc2).is_ok());
        assert_eq!(registry.len(), 2);
    }

    #[test]
    fn registry_rejects_duplicate_ids() {
        let mut registry = SystemRegistry::new();
        
        let id = SystemId::new(TypeId::of::<()>(), "test_system");
        let desc1 = SystemDescriptor::new(
            id, Phase::Update, vec![], vec![], false, false,
        );
        let desc2 = SystemDescriptor::new(
            id, Phase::Simulation, vec![], vec![], true, true,
        );
        
        assert!(registry.register(desc1).is_ok());
        
        let result = registry.register(desc2);
        assert!(matches!(result, Err(RegistryError::DuplicateId(dup_id)) if dup_id == id));
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn registry_iterates_in_stable_order() {
        let mut registry = SystemRegistry::new();
        
        let id1 = SystemId::new(TypeId::of::<()>(), "alpha");
        let id2 = SystemId::new(TypeId::of::<&()>(), "beta");
        let id3 = SystemId::new(TypeId::of::<&&()>(), "gamma");
        
        registry.register(SystemDescriptor::new(id1, Phase::Update, vec![], vec![], false, false)).unwrap();
        registry.register(SystemDescriptor::new(id2, Phase::Update, vec![], vec![], false, false)).unwrap();
        registry.register(SystemDescriptor::new(id3, Phase::Update, vec![], vec![], false, false)).unwrap();
        
        let names: Vec<&str> = registry.iter().map(|d| d.id().name()).collect();
        assert_eq!(names, vec!["alpha", "beta", "gamma"]);
    }

    #[test]
    fn registry_find_by_id() {
        let mut registry = SystemRegistry::new();
        
        let id = SystemId::new(TypeId::of::<()>(), "findable");
        let descriptor = SystemDescriptor::new(
            id, Phase::Simulation, vec![], vec![], true, true,
        );
        
        registry.register(descriptor).unwrap();
        
        let found = registry.find(id);
        assert!(found.is_some());
        assert_eq!(found.unwrap().id(), id);
        assert!(found.unwrap().is_parallel());
        assert!(found.unwrap().is_hot());
        
        let missing = SystemId::new(TypeId::of::<&()>(), "missing");
        assert!(registry.find(missing).is_none());
    }
}
