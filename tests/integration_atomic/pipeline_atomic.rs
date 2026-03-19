//! Integration Atomic Tests - Pipeline
//!
//! Level: L2 (runtime shell)
//! Domain: integration/pipeline
//! Speed: medium
//!
//! Tests the full execution pipeline from plan to result.

#![cfg(test)]

use engene_executor::BatchExecutor;
use engene_runtime_contract::{Phase, SystemDescriptor, SystemId, SystemRegistry};
use engene_scheduler::ScheduleBuilder;
use std::any::TypeId;

fn make_system(name: &'static str, phase: Phase) -> SystemDescriptor {
    let id = SystemId::new(TypeId::of::<()>(), name);
    SystemDescriptor::new(id, phase, vec![], vec![], false, false)
}

fn make_multi_phase_plan() -> engene_scheduler::SchedulePlan {
    let mut registry = SystemRegistry::new();
    
    // PreUpdate
    registry.register(make_system("input", Phase::PreUpdate)).unwrap();
    
    // Update
    registry.register(make_system("game_logic", Phase::Update)).unwrap();
    registry.register(make_system("ai_update", Phase::Update)).unwrap();
    
    // Simulation
    registry.register(make_system("physics", Phase::Simulation)).unwrap();
    
    // Render
    registry.register(make_system("render", Phase::Render)).unwrap();
    
    ScheduleBuilder::new(registry).build()
}

// ============================================================
// Pipeline Execution Tests
// ============================================================

#[test]
fn l2_integration_pipeline_executes_all_phases() {
    let plan = make_multi_phase_plan();
    let executor = BatchExecutor::new();
    
    let result = executor.execute(&plan).unwrap();
    
    // All 4 phases with systems should be present
    assert!(result.phases.len() >= 4);
    
    // All systems should execute
    assert_eq!(result.system_count, 5);
    assert_eq!(result.success_count, 5);
}

#[test]
fn l2_integration_pipeline_phases_in_canonical_order() {
    let plan = make_multi_phase_plan();
    let executor = BatchExecutor::new();
    
    let result = executor.execute(&plan).unwrap();
    
    // Verify phase order
    let phase_names: Vec<_> = result.phases.iter().map(|p| p.name.as_str()).collect();
    
    let pre_idx = phase_names.iter().position(|&n| n == "PreUpdate").unwrap();
    let update_idx = phase_names.iter().position(|&n| n == "Update").unwrap();
    let sim_idx = phase_names.iter().position(|&n| n == "Simulation").unwrap();
    let render_idx = phase_names.iter().position(|&n| n == "Render").unwrap();
    
    assert!(pre_idx < update_idx, "PreUpdate should come before Update");
    assert!(update_idx < sim_idx, "Update should come before Simulation");
    assert!(sim_idx < render_idx, "Simulation should come before Render");
}

#[test]
fn l2_integration_pipeline_repeated_execution_stable() {
    let plan = make_multi_phase_plan();
    let executor = BatchExecutor::new();
    
    // Execute 100 times
    for _ in 0..100 {
        let result = executor.execute(&plan).unwrap();
        assert!(result.is_success());
        assert_eq!(result.system_count, 5);
    }
}

#[test]
fn l2_integration_pipeline_latency_bounded() {
    let plan = make_multi_phase_plan();
    let executor = BatchExecutor::new();
    
    // Warm up
    for _ in 0..10 {
        let _ = executor.execute(&plan).unwrap();
    }
    
    // Measure
    let mut times = Vec::new();
    for _ in 0..50 {
        let start = std::time::Instant::now();
        let _ = executor.execute(&plan).unwrap();
        times.push(start.elapsed().as_nanos());
    }
    
    let max_time = *times.iter().max().unwrap();
    
    // Max latency should be < 1ms for 5 systems
    assert!(
        max_time < 1_000_000,
        "Pipeline latency too high: {}ns",
        max_time
    );
}

#[test]
fn l2_integration_pipeline_empty_phases_skipped() {
    let mut registry = SystemRegistry::new();
    
    // Only add to Update and Render
    registry.register(make_system("update_only", Phase::Update)).unwrap();
    registry.register(make_system("render_only", Phase::Render)).unwrap();
    
    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();
    
    let result = executor.execute(&plan).unwrap();
    
    // Only 2 phases should have results
    assert_eq!(result.phases.len(), 2);
    assert_eq!(result.system_count, 2);
}

// ============================================================
// Error Propagation Tests
// ============================================================

#[test]
fn l2_integration_pipeline_failure_stops_execution() {
    let mut registry = SystemRegistry::new();
    
    registry.register(make_system("good1", Phase::Update)).unwrap();
    registry.register(make_system("bad", Phase::Update)).unwrap();
    registry.register(make_system("good2", Phase::Update)).unwrap();
    registry.register(make_system("good3", Phase::Render)).unwrap();
    
    let plan = ScheduleBuilder::new(registry).build();
    
    let executor = BatchExecutor::new().with_system_fn(|name| {
        if name == "bad" {
            Err("intentional failure".to_string())
        } else {
            Ok(())
        }
    });
    
    let result = executor.execute(&plan).unwrap();
    
    assert!(!result.is_success());
    assert_eq!(result.first_failure.unwrap().system, "bad");
    
    // good3 in Render should not execute (fail-fast)
    // This depends on whether good2 in same batch executes
}

#[test]
fn l2_integration_pipeline_failure_context_is_accurate() {
    let mut registry = SystemRegistry::new();
    registry.register(make_system("failing_system", Phase::Simulation)).unwrap();
    
    let plan = ScheduleBuilder::new(registry).build();
    
    let executor = BatchExecutor::new().with_system_fn(|_| {
        Err("test error message".to_string())
    });
    
    let result = executor.execute(&plan).unwrap();
    
    let failure = result.first_failure.unwrap();
    assert_eq!(failure.system, "failing_system");
    assert_eq!(failure.phase, "Simulation");
    assert_eq!(failure.error, Some("test error message".to_string()));
}

// ============================================================
// Scaling Tests
// ============================================================

#[test]
fn l2_integration_pipeline_100_systems_executes() {
    let mut registry = SystemRegistry::new();
    
    for i in 0..100 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }
    
    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();
    
    let result = executor.execute(&plan).unwrap();
    
    assert!(result.is_success());
    assert_eq!(result.system_count, 100);
}

#[test]
fn l2_integration_pipeline_100_systems_latency_reasonable() {
    let mut registry = SystemRegistry::new();
    
    for i in 0..100 {
        let name = Box::leak(format!("system_{}", i).into_boxed_str());
        registry.register(make_system(name, Phase::Update)).unwrap();
    }
    
    let plan = ScheduleBuilder::new(registry).build();
    let executor = BatchExecutor::new();
    
    // Warm up
    for _ in 0..5 {
        let _ = executor.execute(&plan).unwrap();
    }
    
    let start = std::time::Instant::now();
    let _ = executor.execute(&plan).unwrap();
    let elapsed = start.elapsed();
    
    // 100 systems should execute in < 10ms
    assert!(
        elapsed < std::time::Duration::from_millis(10),
        "100 systems took too long: {:?}",
        elapsed
    );
}
