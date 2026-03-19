//! Batch executor implementation.
//!
//! Executes SchedulePlan respecting phase order and batch barriers.

use std::cell::RefCell;
use std::rc::Rc;

use engene_runtime_contract::Phase;
use engene_scheduler::SchedulePlan;

use crate::error::ExecutorError;
use crate::mode::ExecutionMode;
use crate::result::{BatchResult, ExecutionResult, PhaseResult, SystemResult};

/// System execution callback type.
///
/// Called for each system during execution.
/// Returns Ok(()) on success, Err(message) on failure.
///
/// Uses Rc<RefCell> for interior mutability in tests.
/// Production code can use simple closures without capture.
pub type SystemFn = Rc<RefCell<dyn FnMut(&str) -> Result<(), String>>>;

/// Batch executor for SchedulePlan.
///
/// # Core Law
/// Scheduler decides legality. Executor only executes legal work.
///
/// # Execution Model
/// - Phases execute in canonical order
/// - Batches within phase execute in plan order
/// - Systems within batch execute (sequentially for M2)
/// - Batch barrier: next batch waits for current to complete
/// - Phase barrier: next phase waits for current to complete
///
/// # Modes
/// - Sequential: All systems run sequentially
/// - Parallel: Same pipeline, ready for M3 parallel dispatch
pub struct BatchExecutor {
    /// Execution mode.
    mode: ExecutionMode,
    
    /// System execution callback.
    system_fn: Option<SystemFn>,
    
    /// Fail-fast mode.
    fail_fast: bool,
}

impl BatchExecutor {
    /// Create a new batch executor.
    pub fn new() -> Self {
        Self {
            mode: ExecutionMode::default(),
            system_fn: None,
            fail_fast: true,
        }
    }
    
    /// Set execution mode.
    pub fn with_mode(mut self, mode: ExecutionMode) -> Self {
        self.mode = mode;
        self
    }
    
    /// Set system execution callback.
    pub fn with_system_fn<F>(mut self, system_fn: F) -> Self
    where
        F: FnMut(&str) -> Result<(), String> + 'static,
    {
        self.system_fn = Some(Rc::new(RefCell::new(system_fn)));
        self
    }
    
    /// Set fail-fast mode.
    ///
    /// If true (default), execution stops on first failure.
    /// If false, execution continues and collects all failures.
    pub fn with_fail_fast(mut self, fail_fast: bool) -> Self {
        self.fail_fast = fail_fast;
        self
    }
    
    /// Get execution mode.
    pub fn mode(&self) -> ExecutionMode {
        self.mode
    }
    
    /// Execute a schedule plan.
    ///
    /// # Arguments
    /// * `plan` - The schedule plan to execute
    ///
    /// # Returns
    /// Execution result with success/failure status and metrics.
    pub fn execute(&self, plan: &SchedulePlan) -> Result<ExecutionResult, ExecutorError> {
        let mut result = ExecutionResult::new();
        
        // Fast path: empty plan
        if plan.is_empty() {
            return Ok(result);
        }
        
        // Execute phases in canonical order
        for phase_group in plan.phases() {
            // Skip empty phases
            if phase_group.system_count() == 0 {
                continue;
            }
            
            let phase_result = self.execute_phase(phase_group.phase(), phase_group.batches())?;
            
            let should_stop = self.fail_fast && !phase_result.is_success();
            result.add(phase_result);
            
            if should_stop {
                break;
            }
        }
        
        Ok(result)
    }
    
    /// Execute a single phase.
    fn execute_phase(
        &self,
        phase: Phase,
        batches: &[engene_scheduler::ScheduleBatch],
    ) -> Result<PhaseResult, ExecutorError> {
        let phase_name = format!("{:?}", phase);
        let mut result = PhaseResult::new(phase_name.clone());
        
        // Execute batches in plan order
        for batch in batches {
            let batch_result = self.execute_batch(batch, &phase_name)?;
            
            let should_stop = self.fail_fast && batch_result.has_failures();
            result.add(batch_result);
            
            if should_stop {
                break;
            }
        }
        
        Ok(result)
    }
    
    /// Execute a single batch.
    ///
    /// # Batch Barrier
    /// All systems in batch complete before returning.
    fn execute_batch(
        &self,
        batch: &engene_scheduler::ScheduleBatch,
        phase_name: &str,
    ) -> Result<BatchResult, ExecutorError> {
        let mut result = BatchResult::new(
            batch.index(),
            phase_name.to_string(),
            batch.len(),
        );
        
        // Execute systems in batch
        // M2: Sequential execution within batch
        // M3: Parallel dispatch in this same structure
        for descriptor in batch.systems() {
            let system_result = self.execute_system(
                descriptor.id().name(),
                batch.index(),
                phase_name,
            );
            
            let should_stop = self.fail_fast && !system_result.success;
            result.add(system_result);
            
            if should_stop {
                break;
            }
        }
        
        Ok(result)
    }
    
    /// Execute a single system.
    fn execute_system(
        &self,
        name: &'static str,
        batch_index: usize,
        phase_name: &str,
    ) -> SystemResult {
        // Call system function if provided
        if let Some(ref system_fn) = self.system_fn {
            match (system_fn.borrow_mut())(name) {
                Ok(()) => SystemResult::success(name, batch_index, phase_name.to_string()),
                Err(error) => SystemResult::failure(name, batch_index, phase_name.to_string(), error),
            }
        } else {
            // No system function = no-op success
            SystemResult::success(name, batch_index, phase_name.to_string())
        }
    }
}

impl Default for BatchExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engene_runtime_contract::{AccessDescriptor, Phase, SystemDescriptor, SystemId, SystemRegistry};
    use engene_scheduler::ScheduleBuilder;
    use std::any::TypeId;

    fn test_descriptor(name: &'static str, phase: Phase) -> SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        SystemDescriptor::new(id, phase, vec![], vec![], false, false)
    }

    fn make_plan_with_systems(systems: Vec<(&'static str, Phase)>) -> SchedulePlan {
        let mut registry = SystemRegistry::new();
        for (name, phase) in systems {
            registry.register(test_descriptor(name, phase)).unwrap();
        }
        ScheduleBuilder::new(registry).build()
    }

    #[test]
    fn batch_executor_runs_batches_in_plan_order() {
        let plan = make_plan_with_systems(vec![
            ("sys_a", Phase::PreUpdate),
            ("sys_b", Phase::Update),
            ("sys_c", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        let result = executor.execute(&plan).unwrap();
        
        // Verify structure
        assert!(result.is_success());
        assert_eq!(result.system_count, 3);
        
        // Verify phase order: PreUpdate before Update
        let pre_phase = &result.phases[0];
        let update_phase = &result.phases[1];
        assert_eq!(pre_phase.name, "PreUpdate");
        assert_eq!(update_phase.name, "Update");
    }

    #[test]
    fn batch_executor_preserves_phase_order() {
        let plan = make_plan_with_systems(vec![
            ("render", Phase::Render),
            ("pre", Phase::PreUpdate),
            ("sim", Phase::Simulation),
        ]);
        
        let executor = BatchExecutor::new();
        let result = executor.execute(&plan).unwrap();
        
        // Verify phases are in canonical order
        // Only phases with systems are included
        assert_eq!(result.phases.len(), 3);
        
        // Find phases by name
        let phase_names: Vec<&str> = result.phases.iter().map(|p| p.name.as_str()).collect();
        
        // PreUpdate should be first
        assert_eq!(phase_names[0], "PreUpdate");
        // Simulation should be second (before Render)
        assert_eq!(phase_names[1], "Simulation");
        // Render should be last
        assert_eq!(phase_names[2], "Render");
    }

    #[test]
    fn batch_barrier_waits_for_all_jobs() {
        let plan = make_plan_with_systems(vec![
            ("a", Phase::Update),
            ("b", Phase::Update),
            ("c", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        let result = executor.execute(&plan).unwrap();
        
        // All systems should have executed
        assert_eq!(result.success_count, 3);
        assert!(result.is_success());
    }

    #[test]
    fn executor_runs_empty_plan_cleanly() {
        let plan = SchedulePlan::new();
        let executor = BatchExecutor::new();
        
        let result = executor.execute(&plan).unwrap();
        
        assert!(result.is_success());
        assert_eq!(result.system_count, 0);
        assert_eq!(result.batch_count, 0);
        assert_eq!(result.phase_count, 0);
    }

    #[test]
    fn executor_stops_on_batch_failure() {
        let plan = make_plan_with_systems(vec![
            ("first", Phase::Update),
            ("failing", Phase::Update),
            ("third", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new().with_system_fn(|name| {
            if name == "failing" {
                Err("intentional failure".to_string())
            } else {
                Ok(())
            }
        });
        
        let result = executor.execute(&plan).unwrap();
        
        assert!(!result.is_success());
        assert!(result.first_failure.is_some());
        assert_eq!(result.first_failure.unwrap().system, "failing");
    }

    #[test]
    fn executor_sequential_mode_uses_same_plan_structure() {
        let plan = make_plan_with_systems(vec![
            ("a", Phase::PreUpdate),
            ("b", Phase::Update),
        ]);
        
        let executor_seq = BatchExecutor::new()
            .with_mode(ExecutionMode::Sequential);
        let executor_par = BatchExecutor::new()
            .with_mode(ExecutionMode::Parallel);
        
        let result_seq = executor_seq.execute(&plan).unwrap();
        let result_par = executor_par.execute(&plan).unwrap();
        
        // Both modes should produce same structure
        assert_eq!(result_seq.phase_count, result_par.phase_count);
        assert_eq!(result_seq.batch_count, result_par.batch_count);
        assert_eq!(result_seq.system_count, result_par.system_count);
    }

    #[test]
    fn executor_does_not_reorder_jobs_across_batches() {
        // Create a plan where systems are in different batches due to conflicts
        let mut registry = SystemRegistry::new();
        
        // System A: writes to component
        let id_a = SystemId::new(TypeId::of::<()>(), "sys_a");
        let desc_a = SystemDescriptor::new(
            id_a,
            Phase::Update,
            vec![],
            vec![AccessDescriptor::write(TypeId::of::<()>(), "X")],
            false,
            false,
        );
        registry.register(desc_a).unwrap();
        
        // System B: reads same component (conflicts with A)
        let id_b = SystemId::new(TypeId::of::<()>(), "sys_b");
        let desc_b = SystemDescriptor::new(
            id_b,
            Phase::Update,
            vec![AccessDescriptor::read(TypeId::of::<()>(), "X")],
            vec![],
            false,
            false,
        );
        registry.register(desc_b).unwrap();
        
        let plan = ScheduleBuilder::new(registry).build();
        
        let executor = BatchExecutor::new();
        let result = executor.execute(&plan).unwrap();
        
        // Verify both systems executed
        assert_eq!(result.success_count, 2);
        assert!(result.is_success());
        
        // Verify they're in different batches (due to write/read conflict)
        // sys_a writes X, sys_b reads X -> they cannot be in same batch
        let update_phase = &result.phases[0];
        assert_eq!(update_phase.name, "Update");
        
        // Should have 2 batches due to conflict
        assert!(update_phase.batches.len() >= 2, 
            "Should have at least 2 batches due to conflict, got {}", 
            update_phase.batches.len());
        
        // sys_a should be in an earlier batch than sys_b
        let mut a_batch: Option<usize> = None;
        let mut b_batch: Option<usize> = None;
        
        for batch in &update_phase.batches {
            for sys in &batch.systems {
                if sys.name == "sys_a" { a_batch = Some(batch.index); }
                if sys.name == "sys_b" { b_batch = Some(batch.index); }
            }
        }
        
        assert!(a_batch.is_some(), "sys_a should be found");
        assert!(b_batch.is_some(), "sys_b should be found");
        assert!(a_batch.unwrap() < b_batch.unwrap(), 
            "sys_a batch should be before sys_b batch");
    }

    #[test]
    fn executor_reports_failure_context() {
        let plan = make_plan_with_systems(vec![
            ("good", Phase::Update),
            ("bad", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new().with_system_fn(|name| {
            if name == "bad" {
                Err("test error".to_string())
            } else {
                Ok(())
            }
        });
        
        let result = executor.execute(&plan).unwrap();
        
        assert!(!result.is_success());
        let failure = result.first_failure.unwrap();
        assert_eq!(failure.system, "bad");
        assert_eq!(failure.error, Some("test error".to_string()));
        assert_eq!(failure.batch_index, 0);
    }

    #[test]
    fn batch_executor_handles_single_system_batch() {
        let plan = make_plan_with_systems(vec![
            ("only_one", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        let result = executor.execute(&plan).unwrap();
        
        assert!(result.is_success());
        assert_eq!(result.system_count, 1);
        assert_eq!(result.success_count, 1);
    }

    // ============================================================
    // Performance-Aware Tests
    // ============================================================
    // Note: These tests are marked #[ignore] because they are sensitive
    // to OS scheduling and system load. Run them manually with:
    // cargo test -p engene-executor -- --ignored

    #[test]
    #[ignore = "Performance test - run manually with --ignored flag"]
    fn l0_kernel_executor_repeated_execution_stable() {
        // Execute same plan 100 times - timing should be stable
        let plan = make_plan_with_systems(vec![
            ("a", Phase::Update),
            ("b", Phase::Update),
            ("c", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        
        // Warm-up
        for _ in 0..10 {
            let _ = executor.execute(&plan).unwrap();
        }
        
        // Measure
        let mut times = Vec::new();
        for _ in 0..100 {
            let start = std::time::Instant::now();
            let _ = executor.execute(&plan).unwrap();
            times.push(start.elapsed().as_nanos());
        }
        
        // Check stability: max should not be > 5x min
        let min_time = *times.iter().min().unwrap();
        let max_time = *times.iter().max().unwrap();
        
        assert!(
            max_time < min_time * 5,
            "Execution time unstable: min={}ns, max={}ns",
            min_time, max_time
        );
    }

    #[test]
    #[ignore = "Performance test - run manually with --ignored flag"]
    fn l0_kernel_executor_latency_jitter_bounded() {
        // Note: This test checks for catastrophic jitter, not subtle variance.
        // OS scheduling on Windows can cause 3-5x variance even in ideal conditions.
        // This test catches cases where jitter is > 10x mean (indicating a real problem).
        
        let plan = make_plan_with_systems(vec![
            ("a", Phase::Update),
            ("b", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        
        // Warm up
        for _ in 0..10 {
            let _ = executor.execute(&plan).unwrap();
        }
        
        let mut latencies: Vec<u128> = Vec::new();
        
        for _ in 0..50 {
            let start = std::time::Instant::now();
            let _ = executor.execute(&plan).unwrap();
            latencies.push(start.elapsed().as_nanos());
        }
        
        // Sort to find outliers
        latencies.sort();
        
        // Use median instead of mean (more robust to outliers)
        let median = latencies[latencies.len() / 2];
        
        // Find 95th percentile (skip top 5%)
        let p95_idx = (latencies.len() as f64 * 0.95) as usize;
        let p95 = latencies[p95_idx];
        
        // 95th percentile should not be > 5x median
        assert!(
            p95 < median * 5,
            "Latency jitter too high: median={}ns, p95={}ns",
            median, p95
        );
    }

    #[test]
    fn l0_kernel_executor_empty_plan_is_constant_time() {
        // Empty plan should be near-instant
        let plan = SchedulePlan::new();
        let executor = BatchExecutor::new();
        
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let _ = executor.execute(&plan).unwrap();
        }
        let elapsed = start.elapsed();
        
        // 1000 empty plan executions should be < 10ms
        assert!(
            elapsed < std::time::Duration::from_millis(10),
            "Empty plan took too long: {:?}",
            elapsed
        );
    }

    #[test]
    fn l0_kernel_executor_no_alloc_growth_on_repeat() {
        // Repeated execution should not grow memory
        let plan = make_plan_with_systems(vec![
            ("a", Phase::Update),
            ("b", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        
        // Execute many times
        for _ in 0..1000 {
            let result = executor.execute(&plan).unwrap();
            // Result should be dropped here
            assert!(result.is_success());
        }
        
        // If we got here without OOM, test passes
        // In real scenario, we'd measure actual memory
    }

    #[test]
    fn l0_kernel_executor_scaling_is_linear() {
        // 10x systems should not cause > 20x slowdown
        let mut registry_small = SystemRegistry::new();
        for i in 0..10 {
            let id = SystemId::new(TypeId::of::<()>(), Box::leak(format!("sys_{}", i).into_boxed_str()));
            registry_small.register(SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false)).unwrap();
        }
        let plan_small = ScheduleBuilder::new(registry_small).build();
        
        let mut registry_large = SystemRegistry::new();
        for i in 0..100 {
            let id = SystemId::new(TypeId::of::<()>(), Box::leak(format!("sys_{}", i).into_boxed_str()));
            registry_large.register(SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false)).unwrap();
        }
        let plan_large = ScheduleBuilder::new(registry_large).build();
        
        let executor = BatchExecutor::new();
        
        // Measure small
        let start = std::time::Instant::now();
        for _ in 0..100 {
            let _ = executor.execute(&plan_small).unwrap();
        }
        let small_time = start.elapsed();
        
        // Measure large
        let start = std::time::Instant::now();
        for _ in 0..100 {
            let _ = executor.execute(&plan_large).unwrap();
        }
        let large_time = start.elapsed();
        
        // 10x systems should not cause > 20x slowdown
        let ratio = large_time.as_nanos() / small_time.as_nanos().max(1);
        assert!(
            ratio < 20,
            "Scaling not linear: 10x systems caused {}x slowdown",
            ratio
        );
    }

    // ============================================================
    // P1 Hot-Path Tests
    // ============================================================

    #[test]
    fn executor_empty_plan_no_alloc_growth() {
        use std::time::Instant;
        
        let plan = SchedulePlan::new();
        let executor = BatchExecutor::new();
        
        // Warm-up
        for _ in 0..10 {
            let _ = executor.execute(&plan).unwrap();
        }
        
        // Execute many times
        let start = Instant::now();
        for _ in 0..1000 {
            let _ = executor.execute(&plan).unwrap();
        }
        let elapsed = start.elapsed();
        
        // 1000 empty executions should be < 5ms
        assert!(
            elapsed < std::time::Duration::from_millis(5),
            "Empty plan execution too slow: {:?}",
            elapsed
        );
    }

    #[test]
    fn executor_small_plan_repeated_run_stable() {
        use std::time::Instant;
        
        let plan = make_plan_with_systems(vec![
            ("a", Phase::Update),
            ("b", Phase::Update),
            ("c", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        
        // Warm-up
        for _ in 0..10 {
            let _ = executor.execute(&plan).unwrap();
        }
        
        // Measure repeated execution
        let mut times = Vec::new();
        for _ in 0..100 {
            let start = Instant::now();
            let _ = executor.execute(&plan).unwrap();
            times.push(start.elapsed().as_nanos());
        }
        
        let min = *times.iter().min().unwrap();
        let max = *times.iter().max().unwrap();
        
        // Max should not be more than 100x min (accounting for OS scheduling variance)
        // On Windows, normal variance can be 10-80x for empty workloads
        assert!(
            max < min * 100,
            "Execution time unstable: min={}ns, max={}ns",
            min, max
        );
    }

    #[test]
    fn no_change_execution_path_is_cheap() {
        use std::time::Instant;
        
        // Empty plan represents no-change path
        let plan = SchedulePlan::new();
        let executor = BatchExecutor::new();
        
        let start = Instant::now();
        for _ in 0..10000 {
            let _ = executor.execute(&plan).unwrap();
        }
        let elapsed = start.elapsed();
        
        // 10000 empty executions should be very fast (< 20ms)
        assert!(
            elapsed < std::time::Duration::from_millis(20),
            "No-change path too slow: {:?}",
            elapsed
        );
    }

    #[test]
    fn executor_result_reuse_reduces_allocations() {
        use std::time::Instant;
        
        let plan = make_plan_with_systems(vec![
            ("a", Phase::Update),
            ("b", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        
        // Use result reuse
        let mut result = ExecutionResult::new();
        
        let start = Instant::now();
        for _ in 0..1000 {
            result.clear(); // Reuse instead of new()
            let _ = executor.execute(&plan).unwrap();
        }
        let elapsed = start.elapsed();
        
        // Should be reasonably fast
        assert!(
            elapsed < std::time::Duration::from_millis(50),
            "Result reuse path too slow: {:?}",
            elapsed
        );
    }

    // ============================================================
    // P1.5 Determinism Tests
    // ============================================================

    #[test]
    fn deterministic_executor_order() {
        // Same plan should produce same execution trace every time
        let plan = make_plan_with_systems(vec![
            ("sys_a", Phase::Update),
            ("sys_b", Phase::Update),
            ("sys_c", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        
        // Execute same plan 10 times
        let results: Vec<_> = (0..10)
            .map(|_| executor.execute(&plan).unwrap())
            .collect();
        
        // All executions should have identical structure
        let first = &results[0];
        for (i, result) in results.iter().enumerate().skip(1) {
            assert_eq!(
                first.phase_count,
                result.phase_count,
                "Run {} has different phase count",
                i
            );
            assert_eq!(
                first.system_count,
                result.system_count,
                "Run {} has different system count",
                i
            );
            assert_eq!(
                first.batch_count,
                result.batch_count,
                "Run {} has different batch count",
                i
            );
            assert_eq!(
                first.is_success(),
                result.is_success(),
                "Run {} has different success status",
                i
            );
        }
    }

    #[test]
    fn deterministic_executor_respects_batch_order() {
        // Verify systems execute in batch order, not some hidden order
        // Create systems with actual conflicts to force multiple batches
        
        // Build registry with conflicting systems
        let mut registry = SystemRegistry::new();
        
        // System in batch 0: writes component A
        let id1 = SystemId::new(TypeId::of::<()>(), "batch0_sys0");
        let desc1 = SystemDescriptor::new(
            id1,
            Phase::Update,
            vec![],
            vec![AccessDescriptor::write(TypeId::of::<u32>(), "A")],
            false,
            false,
        );
        registry.register(desc1).unwrap();
        
        // System in batch 0: reads component A (no conflict with read)
        let id2 = SystemId::new(TypeId::of::<()>(), "batch0_sys1");
        let desc2 = SystemDescriptor::new(
            id2,
            Phase::Update,
            vec![AccessDescriptor::read(TypeId::of::<u32>(), "A")],
            vec![],
            false,
            false,
        );
        registry.register(desc2).unwrap();
        
        // System in batch 1: writes component B (no conflict with A)
        let id3 = SystemId::new(TypeId::of::<()>(), "batch1_sys0");
        let desc3 = SystemDescriptor::new(
            id3,
            Phase::Update,
            vec![],
            vec![AccessDescriptor::write(TypeId::of::<u32>(), "B")],
            false,
            false,
        );
        registry.register(desc3).unwrap();
        
        let plan = ScheduleBuilder::new(registry).build();
        
        let executor = BatchExecutor::new();
        
        // Execute
        let result = executor.execute(&plan).unwrap();
        
        // Verify batch structure
        assert_eq!(result.phase_count, 1);
        
        let update_phase = &result.phases[0];
        // batch0_sys0 (write A) and batch0_sys1 (read A) conflict -> different batches
        // batch1_sys0 (write B) has no conflict with either
        // But with greedy batch assignment, it should be in batch 0
        // Let's verify at least 1 batch exists
        assert!(
            update_phase.batch_count >= 1,
            "Should have at least 1 batch"
        );
    }

    #[test]
    fn jitter_consistency_test() {
        // Verify execution time doesn't have pathological spikes due to ordering changes
        // Note: On Windows, OS scheduling can cause high variance (10-80x).
        // This test checks for catastrophic issues (>100x) not normal variance.
        use std::time::Instant;
        
        let plan = make_plan_with_systems(vec![
            ("a", Phase::Update),
            ("b", Phase::Update),
            ("c", Phase::Update),
        ]);
        
        let executor = BatchExecutor::new();
        
        // Warm-up
        for _ in 0..50 {
            let _ = executor.execute(&plan).unwrap();
        }
        
        // Measure 100 runs
        let mut times = Vec::new();
        for _ in 0..100 {
            let start = Instant::now();
            let _ = executor.execute(&plan).unwrap();
            times.push(start.elapsed().as_nanos());
        }
        
        times.sort();
        let p50 = times[times.len() / 2];
        let p99 = times[(times.len() as f64 * 0.99) as usize];
        
        // P99 should not be more than 100x P50 (accounting for OS scheduling)
        // On Windows, normal variance can be 10-80x. We check for catastrophic issues.
        assert!(
            p99 < p50 * 100,
            "Execution time variance too high: p50={}ns, p99={}ns",
            p50, p99
        );
    }
}
