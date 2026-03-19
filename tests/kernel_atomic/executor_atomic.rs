//! Kernel Atomic Tests - Executor
//!
//! Level: L0 (unit/atomics)
//! Domain: kernel/executor
//! Speed: quick
//!
//! Tests the fundamental contracts of the executor system.

#![cfg(test)]

use engene_executor::{BatchExecutor, ExecutionMode, ExecutionResult, ExecutorError, WorkerPool};
use engene_runtime_contract::{AccessDescriptor, Phase, SystemDescriptor, SystemId, SystemRegistry};
use engene_scheduler::ScheduleBuilder;
use std::any::TypeId;

fn make_test_system(name: &'static str, phase: Phase) -> SystemDescriptor {
    let id = SystemId::new(TypeId::of::<()>(), name);
    SystemDescriptor::new(id, phase, vec![], vec![], false, false)
}

fn make_plan_with_systems(systems: Vec<(&'static str, Phase)>) -> engene_scheduler::SchedulePlan {
    let mut registry = SystemRegistry::new();
    for (name, phase) in systems {
        registry.register(make_test_system(name, phase)).unwrap();
    }
    ScheduleBuilder::new(registry).build()
}

// ============================================================
// WorkerPool Tests
// ============================================================

#[test]
fn l0_kernel_pool_creates_with_workers() {
    let pool = WorkerPool::new(4);
    assert_eq!(pool.worker_count(), 4);
}

#[test]
fn l0_kernel_pool_starts_not_started() {
    let pool = WorkerPool::new(2);
    assert!(!pool.is_started());
}

#[test]
fn l0_kernel_pool_start_transitions_to_started() {
    let pool = WorkerPool::new(2);
    pool.start().unwrap();
    assert!(pool.is_started());
}

#[test]
fn l0_kernel_pool_shutdown_transitions_to_shutdown() {
    let pool = WorkerPool::new(2);
    pool.start().unwrap();
    pool.shutdown().unwrap();
    assert!(pool.is_shutdown());
}

#[test]
fn l0_kernel_pool_double_start_returns_error() {
    let pool = WorkerPool::new(2);
    pool.start().unwrap();
    
    let result = pool.start();
    assert!(matches!(result, Err(ExecutorError::AlreadyStarted)));
}

#[test]
fn l0_kernel_pool_double_shutdown_returns_error() {
    let pool = WorkerPool::new(2);
    pool.start().unwrap();
    pool.shutdown().unwrap();
    
    let result = pool.shutdown();
    assert!(matches!(result, Err(ExecutorError::ShutDown)));
}

#[test]
fn l0_kernel_pool_execute_without_start_returns_error() {
    let pool = WorkerPool::new(2);
    let plan = engene_scheduler::SchedulePlan::new();
    
    let result = pool.execute_sequential(&plan);
    assert!(matches!(result, Err(ExecutorError::NotStarted)));
}

#[test]
fn l0_kernel_pool_execute_after_shutdown_returns_error() {
    let pool = WorkerPool::new(2);
    pool.start().unwrap();
    pool.shutdown().unwrap();
    
    let plan = engene_scheduler::SchedulePlan::new();
    let result = pool.execute_sequential(&plan);
    assert!(matches!(result, Err(ExecutorError::ShutDown)));
}

#[test]
#[should_panic(expected = "Worker count must be > 0")]
fn l0_kernel_pool_zero_workers_panics() {
    let _pool = WorkerPool::new(0);
}

// ============================================================
// ExecutionMode Tests
// ============================================================

#[test]
fn l0_kernel_mode_default_is_sequential() {
    let mode = ExecutionMode::default();
    assert!(mode.is_sequential());
    assert!(!mode.is_parallel());
}

#[test]
fn l0_kernel_mode_parallel_detected() {
    let mode = ExecutionMode::Parallel;
    assert!(mode.is_parallel());
    assert!(!mode.is_sequential());
}

// ============================================================
// BatchExecutor Tests
// ============================================================

#[test]
fn l0_kernel_batch_executor_creates_default() {
    let executor = BatchExecutor::new();
    assert!(executor.mode().is_sequential());
}

#[test]
fn l0_kernel_batch_executor_executes_empty_plan() {
    let plan = engene_scheduler::SchedulePlan::new();
    let executor = BatchExecutor::new();
    
    let result = executor.execute(&plan).unwrap();
    
    assert!(result.is_success());
    assert_eq!(result.system_count, 0);
}

#[test]
fn l0_kernel_batch_executor_executes_single_system() {
    let plan = make_plan_with_systems(vec![("test", Phase::Update)]);
    let executor = BatchExecutor::new();
    
    let result = executor.execute(&plan).unwrap();
    
    assert!(result.is_success());
    assert_eq!(result.system_count, 1);
    assert_eq!(result.success_count, 1);
}

#[test]
fn l0_kernel_batch_executor_executes_multiple_systems() {
    let plan = make_plan_with_systems(vec![
        ("a", Phase::Update),
        ("b", Phase::Update),
        ("c", Phase::Update),
    ]);
    let executor = BatchExecutor::new();
    
    let result = executor.execute(&plan).unwrap();
    
    assert!(result.is_success());
    assert_eq!(result.system_count, 3);
    assert_eq!(result.success_count, 3);
}

#[test]
fn l0_kernel_batch_executor_preserves_phase_order() {
    let plan = make_plan_with_systems(vec![
        ("render", Phase::Render),
        ("pre", Phase::PreUpdate),
        ("sim", Phase::Simulation),
    ]);
    let executor = BatchExecutor::new();
    
    let result = executor.execute(&plan).unwrap();
    
    // Phases should be in canonical order
    assert_eq!(result.phases[0].name, "PreUpdate");
    assert_eq!(result.phases[1].name, "Simulation");
    assert_eq!(result.phases[2].name, "Render");
}

#[test]
fn l0_kernel_batch_executor_stops_on_failure() {
    let plan = make_plan_with_systems(vec![
        ("good", Phase::Update),
        ("bad", Phase::Update),
        ("after", Phase::Update),
    ]);
    
    let executor = BatchExecutor::new().with_system_fn(|name| {
        if name == "bad" {
            Err("intentional failure".to_string())
        } else {
            Ok(())
        }
    });
    
    let result = executor.execute(&plan).unwrap();
    
    assert!(!result.is_success());
    assert!(result.first_failure.is_some());
    assert_eq!(result.first_failure.unwrap().system, "bad");
}

#[test]
fn l0_kernel_batch_executor_reports_failure_context() {
    let plan = make_plan_with_systems(vec![
        ("failing", Phase::Update),
    ]);
    
    let executor = BatchExecutor::new().with_system_fn(|_| {
        Err("test error".to_string())
    });
    
    let result = executor.execute(&plan).unwrap();
    
    assert!(!result.is_success());
    let failure = result.first_failure.unwrap();
    assert_eq!(failure.system, "failing");
    assert_eq!(failure.error, Some("test error".to_string()));
    assert_eq!(failure.batch_index, 0);
    assert_eq!(failure.phase, "Update");
}

#[test]
fn l0_kernel_batch_executor_mode_can_be_set() {
    let executor = BatchExecutor::new().with_mode(ExecutionMode::Parallel);
    assert!(executor.mode().is_parallel());
}

#[test]
fn l0_kernel_batch_executor_same_structure_sequential_parallel() {
    let plan = make_plan_with_systems(vec![
        ("a", Phase::PreUpdate),
        ("b", Phase::Update),
    ]);
    
    let executor_seq = BatchExecutor::new().with_mode(ExecutionMode::Sequential);
    let executor_par = BatchExecutor::new().with_mode(ExecutionMode::Parallel);
    
    let result_seq = executor_seq.execute(&plan).unwrap();
    let result_par = executor_par.execute(&plan).unwrap();
    
    // Both modes should produce same structure
    assert_eq!(result_seq.phase_count, result_par.phase_count);
    assert_eq!(result_seq.batch_count, result_par.batch_count);
    assert_eq!(result_seq.system_count, result_par.system_count);
}

// ============================================================
// ExecutionResult Tests
// ============================================================

#[test]
fn l0_kernel_result_empty_is_success() {
    let result = ExecutionResult::new();
    assert!(result.is_success());
    assert_eq!(result.system_count, 0);
}

#[test]
fn l0_kernel_result_counts_phases() {
    let mut result = ExecutionResult::new();
    
    let mut phase = engene_executor::PhaseResult::new("Update".to_string());
    let batch = engene_executor::BatchResult::new(0, "Update".to_string(), 2);
    phase.add(batch);
    result.add(phase);
    
    assert_eq!(result.phase_count, 1);
}

#[test]
fn l0_kernel_result_aggregates_counts() {
    let mut result = ExecutionResult::new();
    
    let mut phase = engene_executor::PhaseResult::new("Update".to_string());
    let mut batch = engene_executor::BatchResult::new(0, "Update".to_string(), 2);
    batch.add(engene_executor::SystemResult::success("a", 0, "Update".to_string()));
    batch.add(engene_executor::SystemResult::success("b", 0, "Update".to_string()));
    phase.add(batch);
    result.add(phase);
    
    assert_eq!(result.system_count, 2);
    assert_eq!(result.success_count, 2);
    assert_eq!(result.failed_count, 0);
}
