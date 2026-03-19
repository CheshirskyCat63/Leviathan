//! ENGENE Executor - Worker Pool / Multithreaded Execution (Wave 3).
//!
//! # Purpose
//! Minimal multithreaded executor for SchedulePlan execution.
//!
//! # Core Law
//! Scheduler decides legality. Executor only executes legal work.
//!
//! # What This Is
//! - WorkerPool: Fixed-size thread pool with explicit lifecycle
//! - BatchExecutor: Executes SchedulePlan with phase/batch ordering
//! - ExecutionMode: Sequential vs Parallel selection
//! - ExecutionResult: Result types with failure context
//!
//! # What This Is NOT
//! - NOT a work-stealing scheduler
//! - NOT an adaptive planner
//! - NOT a dynamic task system
//! - NOT engine-specific
//!
//! # Lifecycle
//! 1. BatchExecutor::new() - create executor
//! 2. executor.execute(&plan) - execute schedule
//! 3. Check ExecutionResult for success/failure
//!
//! # Execution Model
//! - Phases execute in canonical order
//! - Batches within phase execute in plan order
//! - Systems within batch execute (sequentially for M2)
//! - Batch barrier: next batch waits for current to complete
//! - Phase barrier: next phase waits for current to complete
//!
//! # Unsafe Policy (ECR_09)
//! This crate minimizes unsafe. Thread synchronization uses safe abstractions.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod batch;
pub mod error;
pub mod job;
pub mod mode;
pub mod pool;
pub mod result;

pub use batch::BatchExecutor;
pub use error::ExecutorError;
pub use job::JobUnit;
pub use mode::ExecutionMode;
pub use pool::WorkerPool;
pub use result::{BatchResult, ExecutionResult, FailureContext, PhaseResult, SystemResult};

#[cfg(test)]
mod tests {
    use super::*;
    use engene_runtime_contract::{Phase, SystemDescriptor, SystemId, SystemRegistry};
    use engene_scheduler::ScheduleBuilder;
    use std::any::TypeId;

    fn test_descriptor(name: &'static str, phase: Phase) -> SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        SystemDescriptor::new(id, phase, vec![], vec![], false, false)
    }

    fn make_plan_with_systems(systems: Vec<(&'static str, Phase)>) -> engene_scheduler::SchedulePlan {
        let mut registry = SystemRegistry::new();
        for (name, phase) in systems {
            registry.register(test_descriptor(name, phase)).unwrap();
        }
        ScheduleBuilder::new(registry).build()
    }

    #[test]
    fn worker_pool_starts_and_stops_cleanly() {
        let pool = WorkerPool::new(2);
        pool.start().expect("Failed to start pool");
        pool.shutdown().expect("Failed to shutdown pool");
    }

    #[test]
    fn worker_pool_no_thread_leak() {
        for _ in 0..10 {
            let pool = WorkerPool::new(4);
            pool.start().expect("Failed to start pool");
            pool.shutdown().expect("Failed to shutdown pool");
        }
    }

    #[test]
    fn worker_pool_handles_empty_plan() {
        let pool = WorkerPool::new(2);
        pool.start().expect("Failed to start pool");
        
        let plan = engene_scheduler::SchedulePlan::new();
        let result = pool.execute_sequential(&plan);
        assert!(result.is_ok());
        
        pool.shutdown().expect("Failed to shutdown pool");
    }

    #[test]
    fn execution_mode_defaults_to_sequential() {
        let mode = ExecutionMode::default();
        assert!(matches!(mode, ExecutionMode::Sequential));
    }

    #[test]
    fn worker_pool_can_be_created_with_various_sizes() {
        for size in [1, 2, 4, 8, 16] {
            let pool = WorkerPool::new(size);
            pool.start().expect("Failed to start pool");
            pool.shutdown().expect("Failed to shutdown pool");
        }
    }

    #[test]
    fn worker_pool_rejects_zero_workers() {
        let result = std::panic::catch_unwind(|| {
            let _pool = WorkerPool::new(0);
        });
        assert!(result.is_err());
    }

    #[test]
    fn batch_executor_integration() {
        let plan = make_plan_with_systems(vec![
            ("sys_a", Phase::PreUpdate),
            ("sys_b", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new().with_system_fn(|_| Ok(()));
        let result = executor.execute(&plan).unwrap();
        
        assert!(result.is_success());
        assert_eq!(result.system_count, 2);
    }
}
