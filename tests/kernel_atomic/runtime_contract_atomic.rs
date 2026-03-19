//! Kernel Atomic Tests - Runtime Contract
//!
//! Level: L0 (unit/atomics)
//! Domain: kernel/runtime_contract
//! Speed: quick
//!
//! Tests the fundamental contracts of the runtime system.

#![cfg(test)]

use engene_runtime_contract::{AccessDescriptor, Phase, SystemDescriptor, SystemId, SystemRegistry};
use std::any::TypeId;

// ============================================================
// SystemId Tests
// ============================================================

#[test]
fn l0_kernel_system_id_creates_unique_ids() {
    let id1 = SystemId::new(TypeId::of::<()>(), "system_a");
    let id2 = SystemId::new(TypeId::of::<()>(), "system_b");
    
    assert_ne!(id1, id2, "Different names should produce different IDs");
}

#[test]
fn l0_kernel_system_id_same_name_same_type_equal() {
    let id1 = SystemId::new(TypeId::of::<()>(), "system");
    let id2 = SystemId::new(TypeId::of::<()>(), "system");
    
    assert_eq!(id1, id2, "Same name and type should be equal");
}

#[test]
fn l0_kernel_system_id_name_preserved() {
    let id = SystemId::new(TypeId::of::<()>(), "physics_system");
    assert_eq!(id.name(), "physics_system");
}

// ============================================================
// Phase Tests
// ============================================================

#[test]
fn l0_kernel_phase_canonical_order_defined() {
    // Phases should have a defined canonical order
    let phases = [
        Phase::PreUpdate,
        Phase::Update,
        Phase::PostUpdate,
        Phase::Simulation,
        Phase::Render,
    ];
    
    // Verify all phases are distinct
    for (i, p1) in phases.iter().enumerate() {
        for (j, p2) in phases.iter().enumerate() {
            if i != j {
                assert_ne!(p1, p2, "Phases should be distinct");
            }
        }
    }
}

#[test]
fn l0_kernel_phase_debug_format_readable() {
    let phase = Phase::PreUpdate;
    let debug_str = format!("{:?}", phase);
    assert!(debug_str.contains("PreUpdate"));
}

// ============================================================
// AccessDescriptor Tests
// ============================================================

#[test]
fn l0_kernel_access_descriptor_read_creates_read_access() {
    let access = AccessDescriptor::read(TypeId::of::<()>(), "Component");
    assert!(!access.is_write());
    assert!(access.is_read());
}

#[test]
fn l0_kernel_access_descriptor_write_creates_write_access() {
    let access = AccessDescriptor::write(TypeId::of::<()>(), "Component");
    assert!(access.is_write());
    assert!(!access.is_read());
}

#[test]
fn l0_kernel_access_descriptor_component_type_preserved() {
    let component_type = TypeId::of::<()>();
    let access = AccessDescriptor::read(component_type, "Test");
    assert_eq!(access.component_type(), component_type);
}

#[test]
fn l0_kernel_access_descriptor_name_preserved() {
    let access = AccessDescriptor::read(TypeId::of::<()>(), "Position");
    assert_eq!(access.name(), "Position");
}

// ============================================================
// SystemDescriptor Tests
// ============================================================

#[test]
fn l0_kernel_system_descriptor_creates_valid_descriptor() {
    let id = SystemId::new(TypeId::of::<()>(), "test");
    let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
    
    assert_eq!(desc.id().name(), "test");
    assert_eq!(desc.phase(), Phase::Update);
}

#[test]
fn l0_kernel_system_descriptor_reads_empty_by_default() {
    let id = SystemId::new(TypeId::of::<()>(), "test");
    let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
    
    assert!(desc.reads().is_empty());
}

#[test]
fn l0_kernel_system_descriptor_writes_empty_by_default() {
    let id = SystemId::new(TypeId::of::<()>(), "test");
    let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
    
    assert!(desc.writes().is_empty());
}

#[test]
fn l0_kernel_system_descriptor_stores_reads() {
    let id = SystemId::new(TypeId::of::<()>(), "test");
    let read_access = AccessDescriptor::read(TypeId::of::<()>(), "A");
    let desc = SystemDescriptor::new(id, Phase::Update, vec![read_access.clone()], vec![], false, false);
    
    assert_eq!(desc.reads().len(), 1);
    assert_eq!(desc.reads()[0].component_type(), read_access.component_type());
}

#[test]
fn l0_kernel_system_descriptor_stores_writes() {
    let id = SystemId::new(TypeId::of::<()>(), "test");
    let write_access = AccessDescriptor::write(TypeId::of::<()>(), "B");
    let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![write_access.clone()], false, false);
    
    assert_eq!(desc.writes().len(), 1);
    assert_eq!(desc.writes()[0].component_type(), write_access.component_type());
}

// ============================================================
// SystemRegistry Tests
// ============================================================

#[test]
fn l0_kernel_registry_creates_empty() {
    let registry = SystemRegistry::new();
    assert!(registry.is_empty());
}

#[test]
fn l0_kernel_registry_registers_system() {
    let mut registry = SystemRegistry::new();
    let id = SystemId::new(TypeId::of::<()>(), "test");
    let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
    
    let result = registry.register(desc);
    assert!(result.is_ok());
    assert!(!registry.is_empty());
}

#[test]
fn l0_kernel_registry_rejects_duplicate_systems() {
    let mut registry = SystemRegistry::new();
    let id = SystemId::new(TypeId::of::<()>(), "test");
    
    let desc1 = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
    let desc2 = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
    
    registry.register(desc1).unwrap();
    let result = registry.register(desc2);
    
    assert!(result.is_err());
}

#[test]
fn l0_kernel_registry_counts_systems() {
    let mut registry = SystemRegistry::new();
    
    let id1 = SystemId::new(TypeId::of::<()>(), "sys_a");
    let id2 = SystemId::new(TypeId::of::<()>(), "sys_b");
    
    registry.register(SystemDescriptor::new(id1, Phase::Update, vec![], vec![], false, false)).unwrap();
    registry.register(SystemDescriptor::new(id2, Phase::Update, vec![], vec![], false, false)).unwrap();
    
    assert_eq!(registry.len(), 2);
}

#[test]
fn l0_kernel_registry_clears_all_systems() {
    let mut registry = SystemRegistry::new();
    
    let id = SystemId::new(TypeId::of::<()>(), "sys");
    registry.register(SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false)).unwrap();
    
    registry.clear();
    
    assert!(registry.is_empty());
}

#[test]
fn l0_kernel_registry_iterates_systems() {
    let mut registry = SystemRegistry::new();
    
    let id1 = SystemId::new(TypeId::of::<()>(), "sys_a");
    let id2 = SystemId::new(TypeId::of::<()>(), "sys_b");
    
    registry.register(SystemDescriptor::new(id1, Phase::Update, vec![], vec![], false, false)).unwrap();
    registry.register(SystemDescriptor::new(id2, Phase::Update, vec![], vec![], false, false)).unwrap();
    
    let count = registry.iter().count();
    assert_eq!(count, 2);
}
