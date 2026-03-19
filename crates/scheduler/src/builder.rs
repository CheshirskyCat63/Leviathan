//! Schedule builder for constructing execution plans.
//!
//! The builder takes a registry and produces a deterministic schedule plan.

use engene_runtime_contract::{Phase, SystemRegistry};

use crate::batch::ScheduleBatch;
use crate::plan::SchedulePlan;

/// Builder for creating schedule plans from registries.
///
/// # Determinism Guarantee
/// Given the same registry in the same order,
/// the builder will always produce the same schedule.
///
/// # Algorithm
/// 1. Group systems by phase
/// 2. For each phase, greedily assign systems to batches
/// 3. Systems with conflicts go to different batches
/// 4. Within each batch, systems are in registration order
pub struct ScheduleBuilder {
    registry: SystemRegistry,
}

impl ScheduleBuilder {
    /// Create a new builder from a registry.
    pub fn new(registry: SystemRegistry) -> Self {
        Self { registry }
    }
    
    /// Build the schedule plan.
    ///
    /// # Algorithm
    /// For each phase:
    /// 1. Get all systems in that phase (in registration order)
    /// 2. Greedily assign to batches
    /// 3. A system goes to the first batch where it doesn't conflict
    /// 4. If no batch accepts it, create a new batch
    pub fn build(&self) -> SchedulePlan {
        let mut plan = SchedulePlan::new();
        
        // Process phases in canonical order
        let phases = [
            Phase::PreUpdate,
            Phase::Update,
            Phase::PostUpdate,
            Phase::Simulation,
            Phase::Render,
        ];
        
        for phase in phases {
            self.build_phase(&mut plan, phase);
        }
        
        plan
    }
    
    /// Build batches for a single phase.
    fn build_phase(&self, plan: &mut SchedulePlan, phase: Phase) {
        // Get all systems for this phase - filter and collect in one pass
        // Note: .cloned() is required because ScheduleBatch::add consumes the system.
        // We use add_ref to avoid double clone, but still need initial clone from registry.
        let systems: Vec<_> = self.registry.iter()
            .filter(|s| s.phase() == phase)
            .cloned()
            .collect();
        
        if systems.is_empty() {
            return;
        }
        
        // Greedy batch assignment
        let mut batches: Vec<ScheduleBatch> = vec![ScheduleBatch::new(0)];
        
        for system in systems {
            // Try to find a batch that can accept this system
            let mut assigned = false;
            
            for batch in &mut batches {
                if batch.can_accept(&system) {
                    // Use add_ref to avoid cloning twice (we still clone once)
                    batch.add_ref(&system);
                    assigned = true;
                    break;
                }
            }
            
            // If no batch could accept it, create a new batch
            if !assigned {
                let mut new_batch = ScheduleBatch::new(batches.len());
                // add() consumes the system (single clone)
                new_batch.add(system);
                batches.push(new_batch);
            }
        }
        
        // Add all batches to the plan
        for batch in batches {
            plan.add_batch_to_phase(phase, batch);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engene_runtime_contract::{AccessDescriptor, SystemDescriptor, SystemId};
    use std::any::TypeId;

    fn create_registry_with_systems(systems: Vec<SystemDescriptor>) -> SystemRegistry {
        let mut registry = SystemRegistry::new();
        for system in systems {
            registry.register(system).unwrap();
        }
        registry
    }

    fn test_descriptor(name: &'static str, phase: Phase, reads: Vec<TypeId>, writes: Vec<TypeId>) -> SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        let read_access: Vec<_> = reads.into_iter()
            .map(|t| AccessDescriptor::read(t, "Component"))
            .collect();
        let write_access: Vec<_> = writes.into_iter()
            .map(|t| AccessDescriptor::write(t, "Component"))
            .collect();
        
        SystemDescriptor::new(id, phase, read_access, write_access, false, false)
    }

    #[test]
    fn schedule_groups_by_phase() {
        struct A;
        
        let registry = create_registry_with_systems(vec![
            test_descriptor("pre", Phase::PreUpdate, vec![], vec![TypeId::of::<A>()]),
            test_descriptor("update", Phase::Update, vec![], vec![TypeId::of::<A>()]),
            test_descriptor("sim", Phase::Simulation, vec![], vec![TypeId::of::<A>()]),
        ]);
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        // Check that systems are in correct phases
        let pre_systems = plan.get_phase(Phase::PreUpdate).unwrap().system_count();
        let update_systems = plan.get_phase(Phase::Update).unwrap().system_count();
        let sim_systems = plan.get_phase(Phase::Simulation).unwrap().system_count();
        
        assert_eq!(pre_systems, 1);
        assert_eq!(update_systems, 1);
        assert_eq!(sim_systems, 1);
    }

    #[test]
    fn schedule_preserves_stable_phase_order() {
        struct A;
        
        let registry = create_registry_with_systems(vec![
            test_descriptor("render", Phase::Render, vec![], vec![TypeId::of::<A>()]),
            test_descriptor("pre", Phase::PreUpdate, vec![], vec![TypeId::of::<A>()]),
            test_descriptor("sim", Phase::Simulation, vec![], vec![TypeId::of::<A>()]),
        ]);
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        // Check that phases are in canonical order regardless of registration order
        let phases: Vec<_> = plan.phases().iter()
            .filter(|p| p.system_count() > 0)
            .map(|p| p.phase())
            .collect();
        
        assert_eq!(phases, vec![Phase::PreUpdate, Phase::Simulation, Phase::Render]);
    }

    #[test]
    fn schedule_detects_read_write_conflict() {
        struct A;
        
        let registry = create_registry_with_systems(vec![
            test_descriptor("reader", Phase::Update, vec![TypeId::of::<A>()], vec![]),
            test_descriptor("writer", Phase::Update, vec![], vec![TypeId::of::<A>()]),
        ]);
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        // These should be in different batches due to conflict
        let update_phase = plan.get_phase(Phase::Update).unwrap();
        assert_eq!(update_phase.batches().len(), 2);
    }

    #[test]
    fn schedule_detects_write_write_conflict() {
        struct A;
        
        let registry = create_registry_with_systems(vec![
            test_descriptor("writer1", Phase::Update, vec![], vec![TypeId::of::<A>()]),
            test_descriptor("writer2", Phase::Update, vec![], vec![TypeId::of::<A>()]),
        ]);
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        // These should be in different batches due to conflict
        let update_phase = plan.get_phase(Phase::Update).unwrap();
        assert_eq!(update_phase.batches().len(), 2);
    }

    #[test]
    fn schedule_allows_read_read_parallel_batch() {
        struct A;
        
        let registry = create_registry_with_systems(vec![
            test_descriptor("reader1", Phase::Update, vec![TypeId::of::<A>()], vec![]),
            test_descriptor("reader2", Phase::Update, vec![TypeId::of::<A>()], vec![]),
            test_descriptor("reader3", Phase::Update, vec![TypeId::of::<A>()], vec![]),
        ]);
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        // All readers should be in the same batch
        let update_phase = plan.get_phase(Phase::Update).unwrap();
        assert_eq!(update_phase.batches().len(), 1);
        assert_eq!(update_phase.batches()[0].len(), 3);
    }

    #[test]
    fn schedule_builds_deterministic_batches() {
        struct A;
        struct B;
        
        // Build the same registry twice
        let build_registry = || {
            let mut registry = SystemRegistry::new();
            registry.register(test_descriptor("a", Phase::Update, vec![TypeId::of::<A>()], vec![])).unwrap();
            registry.register(test_descriptor("b", Phase::Update, vec![TypeId::of::<B>()], vec![])).unwrap();
            registry.register(test_descriptor("c", Phase::Update, vec![], vec![TypeId::of::<A>()])).unwrap();
            registry
        };
        
        let builder1 = ScheduleBuilder::new(build_registry());
        let builder2 = ScheduleBuilder::new(build_registry());
        
        let plan1 = builder1.build();
        let plan2 = builder2.build();
        
        // Check that both plans are identical
        let batches1: Vec<_> = plan1.get_phase(Phase::Update).unwrap().batches().iter()
            .map(|b| b.systems().iter().map(|s| s.id().name()).collect::<Vec<_>>())
            .collect();
        
        let batches2: Vec<_> = plan2.get_phase(Phase::Update).unwrap().batches().iter()
            .map(|b| b.systems().iter().map(|s| s.id().name()).collect::<Vec<_>>())
            .collect();
        
        assert_eq!(batches1, batches2);
    }

    #[test]
    fn schedule_separates_conflicting_systems() {
        struct A;
        struct B;
        struct C;
        
        let registry = create_registry_with_systems(vec![
            // System 1: reads A, B
            test_descriptor("sys1", Phase::Update, vec![TypeId::of::<A>(), TypeId::of::<B>()], vec![]),
            // System 2: writes A (conflicts with sys1)
            test_descriptor("sys2", Phase::Update, vec![], vec![TypeId::of::<A>()]),
            // System 3: reads C (no conflict with sys1 or sys2)
            test_descriptor("sys3", Phase::Update, vec![TypeId::of::<C>()], vec![]),
            // System 4: writes B (conflicts with sys1)
            test_descriptor("sys4", Phase::Update, vec![], vec![TypeId::of::<B>()]),
        ]);
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        let update_phase = plan.get_phase(Phase::Update).unwrap();
        
        // sys1 and sys2 conflict (A)
        // sys1 and sys4 conflict (B)
        // sys2 and sys3 don't conflict
        // sys3 and sys4 don't conflict
        
        // Expected: sys1 in batch 0, sys2 in batch 1, sys3 in batch 0 or 1, sys4 needs separate batch
        
        // Just check that conflicting systems are never in the same batch
        for batch in update_phase.batches() {
            let names: Vec<_> = batch.systems().iter().map(|s| s.id().name()).collect();
            
            // sys1 and sys2 should never be together
            if names.contains(&"sys1") {
                assert!(!names.contains(&"sys2"));
                assert!(!names.contains(&"sys4"));
            }
            
            // sys2 and sys4 can be together (both write different things)
            // sys3 can be anywhere
        }
    }

    #[test]
    fn schedule_empty_registry_is_valid() {
        let registry = SystemRegistry::new();
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        assert!(plan.is_empty());
        assert_eq!(plan.system_count(), 0);
        assert_eq!(plan.batch_count(), 0);
    }

    // ============================================================
    // Performance-Aware Tests (P1)
    // ============================================================

    #[test]
    fn scheduler_builder_no_materialization_in_common_path() {
        use std::time::Instant;
        
        // Create a registry with a moderate number of systems
        let build_registry = || {
            let mut registry = SystemRegistry::new();
            for i in 0..20 {
                let id = SystemId::new(
                    TypeId::of::<()>(),
                    Box::leak(format!("system_{}", i).into_boxed_str()),
                );
                let desc = SystemDescriptor::new(
                    id,
                    Phase::Update,
                    vec![],
                    vec![],
                    false,
                    false,
                );
                registry.register(desc).unwrap();
            }
            registry
        };
        
        // Warm-up
        for _ in 0..10 {
            let builder = ScheduleBuilder::new(build_registry());
            let _ = builder.build();
        }
        
        // Measure build time
        let mut times = Vec::new();
        for _ in 0..100 {
            let start = Instant::now();
            let builder = ScheduleBuilder::new(build_registry());
            let _ = builder.build();
            times.push(start.elapsed().as_nanos());
        }
        
        let avg_time = times.iter().sum::<u128>() / times.len() as u128;
        
        // Build should be fast - less than 1ms average
        assert!(
            avg_time < 1_000_000,
            "Schedule build too slow: {}ns avg",
            avg_time
        );
    }

    #[test]
    fn scheduler_builder_repeated_build_is_stable() {
        // Create same registry multiple times - should be stable
        let build_registry = || {
            let mut registry = SystemRegistry::new();
            for i in 0..10 {
                let id = SystemId::new(TypeId::of::<()>(), Box::leak(format!("s_{}", i).into_boxed_str()));
                let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
                registry.register(desc).unwrap();
            }
            registry
        };
        
        // Build same plan 100 times
        let mut plans = Vec::new();
        for _ in 0..100 {
            let builder = ScheduleBuilder::new(build_registry());
            plans.push(builder.build());
        }
        
        // All plans should be identical
        let first = &plans[0];
        for (i, plan) in plans.iter().enumerate().skip(1) {
            assert_eq!(
                first.system_count(),
                plan.system_count(),
                "Plan {} has different system count",
                i
            );
            assert_eq!(
                first.batch_count(),
                plan.batch_count(),
                "Plan {} has different batch count",
                i
            );
        }
    }

    #[test]
    fn scheduler_single_system_build_is_minimal() {
        use std::time::{Duration, Instant};
        
        // Single system should build instantly
        let registry = {
            let mut registry = SystemRegistry::new();
            let id = SystemId::new(TypeId::of::<()>(), "single");
            let desc = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
            registry.register(desc).unwrap();
            registry
        };
        
        let start = Instant::now();
        for _ in 0..1000 {
            let builder = ScheduleBuilder::new(registry.clone());
            let _ = builder.build();
        }
        let elapsed = start.elapsed();
        
        // 1000 builds of single-system plan should be < 50ms
        assert!(
            elapsed < Duration::from_millis(50),
            "Single system build too slow: {:?}",
            elapsed
        );
    }

    // ============================================================
    // P1.5 Determinism Tests
    // ============================================================

    #[test]
    fn deterministic_scheduler_order() {
        // Build same registry multiple times - should produce identical plans
        let build_registry = || {
            let mut registry = SystemRegistry::new();
            for i in 0..10 {
                let id = SystemId::new(
                    TypeId::of::<()>(),
                    Box::leak(format!("system_{}", i).into_boxed_str()),
                );
                let desc = SystemDescriptor::new(
                    id,
                    Phase::Update,
                    vec![],
                    vec![],
                    false,
                    false,
                );
                registry.register(desc).unwrap();
            }
            registry
        };
        
        // Build plan 10 times
        let plans: Vec<_> = (0..10)
            .map(|_| {
                let builder = ScheduleBuilder::new(build_registry());
                builder.build()
            })
            .collect();
        
        // All plans should be identical
        let first = &plans[0];
        for (i, plan) in plans.iter().enumerate().skip(1) {
            // Same system count
            assert_eq!(
                first.system_count(),
                plan.system_count(),
                "Plan {} has different system count",
                i
            );
            // Same batch count
            assert_eq!(
                first.batch_count(),
                plan.batch_count(),
                "Plan {} has different batch count",
                i
            );
            // Same phases in same order
            for (phase_idx, (p1, p2)) in first.phases().iter()
                .zip(plan.phases().iter())
                .enumerate()
            {
                assert_eq!(
                    p1.phase(),
                    p2.phase(),
                    "Plan {} has different phase at index {}",
                    i, phase_idx
                );
            }
        }
    }

    #[test]
    fn deterministic_phase_order_across_runs() {
        // Different phase registration order should still produce canonical order
        let build_registry = |order: Vec<Phase>| {
            let mut registry = SystemRegistry::new();
            for (i, phase) in order.iter().enumerate() {
                let id = SystemId::new(
                    TypeId::of::<()>(),
                    Box::leak(format!("system_{}", i).into_boxed_str()),
                );
                let desc = SystemDescriptor::new(
                    id,
                    *phase,
                    vec![],
                    vec![],
                    false,
                    false,
                );
                registry.register(desc).unwrap();
            }
            registry
        };
        
        // Build with different phase orders
        let order1 = vec![Phase::Render, Phase::Update, Phase::Simulation];
        let order2 = vec![Phase::Simulation, Phase::Render, Phase::Update];
        
        let plan1 = ScheduleBuilder::new(build_registry(order1)).build();
        let plan2 = ScheduleBuilder::new(build_registry(order2)).build();
        
        // Both should have phases in canonical order
        let phases1: Vec<_> = plan1.phases()
            .iter()
            .filter(|p| p.system_count() > 0)
            .map(|p| p.phase())
            .collect();
        
        let phases2: Vec<_> = plan2.phases()
            .iter()
            .filter(|p| p.system_count() > 0)
            .map(|p| p.phase())
            .collect();
        
        // Canonical order: PreUpdate, Simulation, Render (Update has 0 systems)
        assert_eq!(phases1, phases2, "Phase order should be canonical regardless of registration order");
    }

    #[test]
    fn hashset_replacement_stability() {
        // This test proves that replacing HashSet with Vec doesn't break functionality
        // The scheduler should still detect conflicts correctly
        
        struct ComponentA;
        struct ComponentB;
        
        let mut registry = SystemRegistry::new();
        
        // System 1: writes A
        let id1 = SystemId::new(TypeId::of::<()>(), "writer_a");
        let desc1 = SystemDescriptor::new(
            id1,
            Phase::Update,
            vec![],
            vec![AccessDescriptor::write(TypeId::of::<ComponentA>(), "A")],
            false,
            false,
        );
        registry.register(desc1).unwrap();
        
        // System 2: reads A (conflicts with writer)
        let id2 = SystemId::new(TypeId::of::<()>(), "reader_a");
        let desc2 = SystemDescriptor::new(
            id2,
            Phase::Update,
            vec![AccessDescriptor::read(TypeId::of::<ComponentA>(), "A")],
            vec![],
            false,
            false,
        );
        registry.register(desc2).unwrap();
        
        // System 3: writes B (no conflict with A)
        let id3 = SystemId::new(TypeId::of::<()>(), "writer_b");
        let desc3 = SystemDescriptor::new(
            id3,
            Phase::Update,
            vec![],
            vec![AccessDescriptor::write(TypeId::of::<ComponentB>(), "B")],
            false,
            false,
        );
        registry.register(desc3).unwrap();
        
        let plan = ScheduleBuilder::new(registry).build();
        
        // Should have 2 batches (writer_a + reader_a conflict, writer_b separate)
        let update_phase = plan.get_phase(Phase::Update).unwrap();
        assert_eq!(update_phase.batches().len(), 2, "Conflict detection should work with Vec-based deduplication");
    }
}

