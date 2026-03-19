//! ENGENE Scheduler - Minimal deterministic schedule prototype.
//!
//! # Purpose (C1)
//! Prove that SystemRegistry is sufficient for building a deterministic execution schedule.
//!
//! # What This Is
//! - ScheduleBuilder: Constructs plans from registries
//! - SchedulePlan: Complete execution schedule
//! - ScheduleBatch: Parallel-safe system groups
//! - Conflict detection: Read/write and write/write conflicts
//!
//! # What This Is NOT
//! - NOT a production scheduler
//! - NOT a multithreaded executor
//! - NOT an adaptive planner
//! - NOT for runtime rescheduling
//!
//! # Unsafe Policy (ECR_09)
//! This crate is safe-by-default. No unsafe code is allowed.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod batch;
pub mod builder;
pub mod plan;

pub use batch::{ScheduleBatch, conflicts};
pub use builder::ScheduleBuilder;
pub use plan::{PhaseGroup, SchedulePlan};

#[cfg(test)]
mod integration_tests {
    use super::*;
    use engene_runtime_contract::{AccessDescriptor, Phase, SystemId, SystemRegistry};
    use std::any::TypeId;

    fn test_descriptor(name: &'static str, phase: Phase, reads: Vec<TypeId>, writes: Vec<TypeId>) -> engene_runtime_contract::SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        let read_access: Vec<_> = reads.into_iter()
            .map(|t| AccessDescriptor::read(t, "Component"))
            .collect();
        let write_access: Vec<_> = writes.into_iter()
            .map(|t| AccessDescriptor::write(t, "Component"))
            .collect();
        
        engene_runtime_contract::SystemDescriptor::new(id, phase, read_access, write_access, false, false)
    }

    #[test]
    fn full_schedule_scenario() {
        // Simulate a realistic game loop scenario
        struct Position;
        struct Velocity;
        struct CollisionCache;
        struct RenderData;
        
        let mut registry = SystemRegistry::new();
        
        // PreUpdate: Input handling
        registry.register(test_descriptor(
            "input_system",
            Phase::PreUpdate,
            vec![],
            vec![TypeId::of::<Velocity>()],
        )).unwrap();
        
        // Update: Game logic (reads Velocity, writes Position)
        registry.register(test_descriptor(
            "game_logic",
            Phase::Update,
            vec![TypeId::of::<Velocity>()],
            vec![TypeId::of::<Position>()],
        )).unwrap();
        
        // Simulation: Physics
        registry.register(test_descriptor(
            "physics_step",
            Phase::Simulation,
            vec![TypeId::of::<Velocity>()],
            vec![TypeId::of::<Position>()],
        )).unwrap();
        
        registry.register(test_descriptor(
            "collision_detect",
            Phase::Simulation,
            vec![TypeId::of::<Position>()],
            vec![TypeId::of::<CollisionCache>()],
        )).unwrap();
        
        // Render
        registry.register(test_descriptor(
            "render_system",
            Phase::Render,
            vec![TypeId::of::<Position>(), TypeId::of::<RenderData>()],
            vec![],
        )).unwrap();
        
        // Build schedule
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        // Verify structure
        assert_eq!(plan.system_count(), 5);
        
        // PreUpdate: 1 system, 1 batch
        let pre = plan.get_phase(Phase::PreUpdate).unwrap();
        assert_eq!(pre.system_count(), 1);
        assert_eq!(pre.batches().len(), 1);
        
        // Update: 1 system, 1 batch
        let update = plan.get_phase(Phase::Update).unwrap();
        assert_eq!(update.system_count(), 1);
        assert_eq!(update.batches().len(), 1);
        
        // Simulation: 2 systems, check if they can be parallel
        let sim = plan.get_phase(Phase::Simulation).unwrap();
        assert_eq!(sim.system_count(), 2);
        // physics_step writes Position, collision_detect reads Position
        // But collision_detect writes CollisionCache, physics_step doesn't touch it
        // They should be in different batches due to Position read/write conflict
        
        // Render: 1 system, 1 batch
        let render = plan.get_phase(Phase::Render).unwrap();
        assert_eq!(render.system_count(), 1);
        assert_eq!(render.batches().len(), 1);
    }

    #[test]
    fn complex_conflict_scenario() {
        struct A;
        struct B;
        struct C;
        
        let mut registry = SystemRegistry::new();
        
        // System 1: reads A, writes B
        registry.register(test_descriptor(
            "sys1",
            Phase::Update,
            vec![TypeId::of::<A>()],
            vec![TypeId::of::<B>()],
        )).unwrap();
        
        // System 2: reads B (conflicts with sys1's write to B)
        registry.register(test_descriptor(
            "sys2",
            Phase::Update,
            vec![TypeId::of::<B>()],
            vec![],
        )).unwrap();
        
        // System 3: writes C (no conflict with sys1 or sys2)
        registry.register(test_descriptor(
            "sys3",
            Phase::Update,
            vec![],
            vec![TypeId::of::<C>()],
        )).unwrap();
        
        // System 4: writes A (conflicts with sys1's read of A)
        registry.register(test_descriptor(
            "sys4",
            Phase::Update,
            vec![],
            vec![TypeId::of::<A>()],
        )).unwrap();
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        let update = plan.get_phase(Phase::Update).unwrap();
        
        // sys1 conflicts with sys2 (B read/write)
        // sys1 conflicts with sys4 (A read/write)
        // sys3 conflicts with nobody
        
        // sys1 should be in batch 0
        // sys2 should be in a later batch (conflicts with sys1)
        // sys3 could be in batch 0 (no conflict with sys1)
        // sys4 should be in a later batch (conflicts with sys1)
        
        // Verify no batch has conflicting systems
        for batch in update.batches() {
            let systems: Vec<_> = batch.systems().iter()
                .map(|s| s.id().name())
                .collect();
            
            // sys1 and sys2 should never be together
            if systems.contains(&"sys1") {
                assert!(!systems.contains(&"sys2"));
                assert!(!systems.contains(&"sys4"));
            }
        }
    }

    #[test]
    fn all_phases_present() {
        struct X;
        
        let mut registry = SystemRegistry::new();
        
        for (phase, name) in [
            (Phase::PreUpdate, "PreUpdate"),
            (Phase::Update, "Update"),
            (Phase::PostUpdate, "PostUpdate"),
            (Phase::Simulation, "Simulation"),
            (Phase::Render, "Render"),
        ] {
            registry.register(test_descriptor(
                name,
                phase,
                vec![],
                vec![TypeId::of::<X>()],
            )).unwrap();
        }
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        // All phases should have exactly one system
        for phase in plan.phases() {
            assert_eq!(phase.system_count(), 1);
        }
    }
}
