//! Kernel Atomic Tests - Scheduler
//!
//! Level: L0 (unit/atomics)
//! Domain: kernel/scheduler
//! Speed: quick
//!
//! Tests the fundamental contracts of the scheduler system.

#![cfg(test)]

use engene_runtime_contract::{AccessDescriptor, Phase, SystemDescriptor, SystemId, SystemRegistry};
use engene_scheduler::{ScheduleBatch, ScheduleBuilder, SchedulePlan};
use std::any::TypeId;

fn make_test_system(name: &'static str, phase: Phase) -> SystemDescriptor {
    let id = SystemId::new(TypeId::of::<()>(), name);
    SystemDescriptor::new(id, phase, vec![], vec![], false, false)
}

fn make_conflicting_systems() -> (SystemDescriptor, SystemDescriptor) {
    let id_a = SystemId::new(TypeId::of::<()>(), "writer");
    let id_b = SystemId::new(TypeId::of::<()>(), "reader");
    
    let sys_a = SystemDescriptor::new(
        id_a,
        Phase::Update,
        vec![],
        vec![AccessDescriptor::write(TypeId::of::<()>(), "X")],
        false,
        false,
    );
    
    let sys_b = SystemDescriptor::new(
        id_b,
        Phase::Update,
        vec![AccessDescriptor::read(TypeId::of::<()>(), "X")],
        vec![],
        false,
        false,
    );
    
    (sys_a, sys_b)
}

// ============================================================
// SchedulePlan Tests
// ============================================================

#[test]
fn l0_kernel_plan_creates_empty() {
    let plan = SchedulePlan::new();
    assert!(plan.is_empty());
    assert_eq!(plan.system_count(), 0);
    assert_eq!(plan.batch_count(), 0);
}

#[test]
fn l0_kernel_plan_has_all_phases() {
    let plan = SchedulePlan::new();
    assert_eq!(plan.phases().len(), 5);
}

#[test]
fn l0_kernel_plan_phases_in_canonical_order() {
    let plan = SchedulePlan::new();
    let phases = plan.phases();
    
    assert_eq!(phases[0].phase(), Phase::PreUpdate);
    assert_eq!(phases[1].phase(), Phase::Update);
    assert_eq!(phases[2].phase(), Phase::PostUpdate);
    assert_eq!(phases[3].phase(), Phase::Simulation);
    assert_eq!(phases[4].phase(), Phase::Render);
}

#[test]
fn l0_kernel_plan_get_phase_by_enum() {
    let plan = SchedulePlan::new();
    
    assert!(plan.get_phase(Phase::Update).is_some());
    assert!(plan.get_phase(Phase::Render).is_some());
}

// ============================================================
// ScheduleBatch Tests
// ============================================================

#[test]
fn l0_kernel_batch_creates_empty() {
    let batch = ScheduleBatch::new(0);
    assert!(batch.is_empty());
    assert_eq!(batch.len(), 0);
}

#[test]
fn l0_kernel_batch_stores_index() {
    let batch = ScheduleBatch::new(3);
    assert_eq!(batch.index(), 3);
}

#[test]
fn l0_kernel_batch_adds_systems() {
    let mut batch = ScheduleBatch::new(0);
    let system = make_test_system("test", Phase::Update);
    
    batch.add(system);
    
    assert_eq!(batch.len(), 1);
    assert!(!batch.is_empty());
}

#[test]
fn l0_kernel_batch_iterates_systems() {
    let mut batch = ScheduleBatch::new(0);
    
    batch.add(make_test_system("a", Phase::Update));
    batch.add(make_test_system("b", Phase::Update));
    
    let names: Vec<_> = batch.systems().iter().map(|s| s.id().name()).collect();
    assert_eq!(names, vec!["a", "b"]);
}

#[test]
fn l0_kernel_batch_accepts_non_conflicting() {
    let mut batch = ScheduleBatch::new(0);
    
    // Non-conflicting: different components
    let id1 = SystemId::new(TypeId::of::<()>(), "sys_a");
    let sys1 = SystemDescriptor::new(
        id1,
        Phase::Update,
        vec![],
        vec![AccessDescriptor::write(TypeId::of::<()>(), "A")],
        false,
        false,
    );
    
    let id2 = SystemId::new(TypeId::of::<()>(), "sys_b");
    let sys2 = SystemDescriptor::new(
        id2,
        Phase::Update,
        vec![],
        vec![AccessDescriptor::write(TypeId::of::<()>(), "B")],
        false,
        false,
    );
    
    batch.add(sys1);
    
    assert!(batch.can_accept(&sys2), "Different components should not conflict");
}

#[test]
fn l0_kernel_batch_rejects_write_write_conflict() {
    let mut batch = ScheduleBatch::new(0);
    
    let id1 = SystemId::new(TypeId::of::<()>(), "sys_a");
    let sys1 = SystemDescriptor::new(
        id1,
        Phase::Update,
        vec![],
        vec![AccessDescriptor::write(TypeId::of::<()>(), "X")],
        false,
        false,
    );
    
    let id2 = SystemId::new(TypeId::of::<()>(), "sys_b");
    let sys2 = SystemDescriptor::new(
        id2,
        Phase::Update,
        vec![],
        vec![AccessDescriptor::write(TypeId::of::<()>(), "X")],
        false,
        false,
    );
    
    batch.add(sys1);
    
    assert!(!batch.can_accept(&sys2), "Write-write to same component should conflict");
}

#[test]
fn l0_kernel_batch_rejects_read_write_conflict() {
    let mut batch = ScheduleBatch::new(0);
    
    let id1 = SystemId::new(TypeId::of::<()>(), "writer");
    let sys1 = SystemDescriptor::new(
        id1,
        Phase::Update,
        vec![],
        vec![AccessDescriptor::write(TypeId::of::<()>(), "X")],
        false,
        false,
    );
    
    let id2 = SystemId::new(TypeId::of::<()>(), "reader");
    let sys2 = SystemDescriptor::new(
        id2,
        Phase::Update,
        vec![AccessDescriptor::read(TypeId::of::<()>(), "X")],
        vec![],
        false,
        false,
    );
    
    batch.add(sys1);
    
    assert!(!batch.can_accept(&sys2), "Read-write to same component should conflict");
}

#[test]
fn l0_kernel_batch_accepts_read_read() {
    let mut batch = ScheduleBatch::new(0);
    
    let id1 = SystemId::new(TypeId::of::<()>(), "reader_a");
    let sys1 = SystemDescriptor::new(
        id1,
        Phase::Update,
        vec![AccessDescriptor::read(TypeId::of::<()>(), "X")],
        vec![],
        false,
        false,
    );
    
    let id2 = SystemId::new(TypeId::of::<()>(), "reader_b");
    let sys2 = SystemDescriptor::new(
        id2,
        Phase::Update,
        vec![AccessDescriptor::read(TypeId::of::<()>(), "X")],
        vec![],
        false,
        false,
    );
    
    batch.add(sys1);
    
    assert!(batch.can_accept(&sys2), "Read-read to same component should not conflict");
}

// ============================================================
// ScheduleBuilder Tests
// ============================================================

#[test]
fn l0_kernel_builder_creates_plan_from_empty_registry() {
    let registry = SystemRegistry::new();
    let builder = ScheduleBuilder::new(registry);
    let plan = builder.build();
    
    assert!(plan.is_empty());
}

#[test]
fn l0_kernel_builder_creates_plan_with_systems() {
    let mut registry = SystemRegistry::new();
    
    registry.register(make_test_system("a", Phase::Update)).unwrap();
    registry.register(make_test_system("b", Phase::Update)).unwrap();
    
    let builder = ScheduleBuilder::new(registry);
    let plan = builder.build();
    
    assert_eq!(plan.system_count(), 2);
}

#[test]
fn l0_kernel_builder_separates_phases() {
    let mut registry = SystemRegistry::new();
    
    registry.register(make_test_system("pre", Phase::PreUpdate)).unwrap();
    registry.register(make_test_system("update", Phase::Update)).unwrap();
    registry.register(make_test_system("render", Phase::Render)).unwrap();
    
    let builder = ScheduleBuilder::new(registry);
    let plan = builder.build();
    
    let pre_phase = plan.get_phase(Phase::PreUpdate).unwrap();
    let update_phase = plan.get_phase(Phase::Update).unwrap();
    let render_phase = plan.get_phase(Phase::Render).unwrap();
    
    assert_eq!(pre_phase.system_count(), 1);
    assert_eq!(update_phase.system_count(), 1);
    assert_eq!(render_phase.system_count(), 1);
}

#[test]
fn l0_kernel_builder_separates_conflicting_systems() {
    let mut registry = SystemRegistry::new();
    
    let (sys_a, sys_b) = make_conflicting_systems();
    registry.register(sys_a).unwrap();
    registry.register(sys_b).unwrap();
    
    let builder = ScheduleBuilder::new(registry);
    let plan = builder.build();
    
    let update_phase = plan.get_phase(Phase::Update).unwrap();
    
    // Conflicting systems should be in different batches
    assert!(update_phase.batches().len() >= 2, 
        "Conflicting systems should be in different batches");
}

#[test]
fn l0_kernel_builder_groups_non_conflicting_systems() {
    let mut registry = SystemRegistry::new();
    
    // Non-conflicting systems: write to different components
    let id1 = SystemId::new(TypeId::of::<()>(), "a");
    let sys1 = SystemDescriptor::new(
        id1,
        Phase::Update,
        vec![],
        vec![AccessDescriptor::write(TypeId::of::<()>(), "A")],
        false,
        false,
    );
    
    let id2 = SystemId::new(TypeId::of::<()>(), "b");
    let sys2 = SystemDescriptor::new(
        id2,
        Phase::Update,
        vec![],
        vec![AccessDescriptor::write(TypeId::of::<()>(), "B")],
        false,
        false,
    );
    
    registry.register(sys1).unwrap();
    registry.register(sys2).unwrap();
    
    let builder = ScheduleBuilder::new(registry);
    let plan = builder.build();
    
    let update_phase = plan.get_phase(Phase::Update).unwrap();
    
    // Non-conflicting systems should be in the same batch
    assert_eq!(update_phase.batches().len(), 1, 
        "Non-conflicting systems should be in the same batch");
    assert_eq!(update_phase.batches()[0].len(), 2);
}
