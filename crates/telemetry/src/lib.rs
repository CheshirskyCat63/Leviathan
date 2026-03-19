//! ENGENE Telemetry - Minimal timing and overhead discipline.
//!
//! # Purpose (D1)
//! Close the first vertical slice: contract → descriptor → view → schedule → timing
//!
//! # Purpose (ECR_05)
//! Hot Path Overhead Discipline: zero hidden overhead in hot paths.
//!
//! # What This Is
//! - TelemetryScope: Duration measurement
//! - SystemTimingRecord: Per-system timing
//! - BatchTimingRecord: Per-batch timing
//! - TelemetryCollector: In-memory collection
//! - TelemetryReport: Final report
//! - Execution shim: Demo system execution with timing
//! - Text dumps: Human-readable output
//! - HotSection: Hot path marker (ECR_05)
//! - AllocationThreshold: Overhead discipline (ECR_05)
//! - AllocationReport: In-memory allocation report (ECR_05)
//!
//! # What This Is NOT
//! - NOT a production telemetry system
//! - NOT based on tracing framework
//! - NOT async or threaded
//! - NOT writing to files
//! - NOT a profiler
//! - NOT a heap profiler
//! - NOT background monitoring
//!
//! # Features
//! - `diagnostic`: Enable allocation counting (has overhead)
//!
//! # Unsafe Policy (ECR_09)
//! This crate is safe-by-default. No unsafe code is allowed.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod collector;
pub mod dump;
pub mod executor;
pub mod overhead;
pub mod thresholds;
pub mod timing;

pub use collector::{TelemetryCollector, TelemetryReport};
pub use dump::{dump_plan, dump_timings};
pub use executor::{execute_plan_noop, execute_plan_with_demo_systems, DemoSystemFn};
pub use overhead::{
    AllocationReport, AllocationThreshold, HotSection, HotSectionRecord, ThresholdViolation as OverheadThresholdViolation,
};
pub use thresholds::{
    check_threshold, ThresholdViolation,
    MAX_ALLOC_PER_TICK, MAX_JITTER_US, MAX_NO_CHANGE_LATENCY_US,
    MAX_SCALING_RATIO, MAX_SMALL_DIRTY_LATENCY_US, MAX_TICK_BUDGET_US,
    STABILITY_ITERATIONS, WARMUP_ITERATIONS,
};
pub use timing::{BatchTimingRecord, SystemTimingRecord, TelemetryScope};

#[cfg(test)]
mod integration_tests {
    use super::*;
    use engene_runtime_contract::{AccessDescriptor, Phase, SystemDescriptor, SystemId, SystemRegistry};
    use engene_scheduler::ScheduleBuilder;
    use std::any::TypeId;
    use std::time::Duration;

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
    fn full_vertical_slice_demo() {
        // This test demonstrates the complete vertical slice:
        // contract → descriptor → registry → schedule → execution → timing
        
        struct Position;
        struct Velocity;
        
        // Step 1: Create registry with systems
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor(
            "input_system",
            Phase::PreUpdate,
            vec![],
            vec![TypeId::of::<Velocity>()],
        )).unwrap();
        
        registry.register(test_descriptor(
            "physics_step",
            Phase::Simulation,
            vec![TypeId::of::<Velocity>()],
            vec![TypeId::of::<Position>()],
        )).unwrap();
        
        registry.register(test_descriptor(
            "render_system",
            Phase::Render,
            vec![TypeId::of::<Position>()],
            vec![],
        )).unwrap();
        
        // Step 2: Build schedule
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        // Step 3: Execute with timing
        let mut collector = TelemetryCollector::new();
        execute_plan_noop(&plan, &mut collector);
        
        // Step 4: Generate report
        let report = collector.into_report();
        
        // Verify the slice is complete
        assert_eq!(report.system_count(), 3);
        assert!(report.total_duration().is_some());
        
        // Step 5: Dump for human inspection
        let plan_dump = dump_plan(&plan);
        let timing_dump = dump_timings(&report);
        
        assert!(plan_dump.contains("input_system"));
        assert!(plan_dump.contains("physics_step"));
        assert!(plan_dump.contains("render_system"));
        
        assert!(timing_dump.contains("input_system"));
        assert!(timing_dump.contains("physics_step"));
        assert!(timing_dump.contains("render_system"));
    }

    #[test]
    fn telemetry_overhead_smoke() {
        // Very rough smoke test that telemetry doesn't add crazy overhead
        
        let mut registry = SystemRegistry::new();
        for i in 0..100 {
            let name = Box::leak(format!("sys_{}", i).into_boxed_str());
            registry.register(test_descriptor(name, Phase::Update, vec![], vec![])).unwrap();
        }
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        let mut collector = TelemetryCollector::new();
        
        let start = std::time::Instant::now();
        execute_plan_noop(&plan, &mut collector);
        let elapsed = start.elapsed();
        
        // 100 no-op systems should complete very quickly
        // This is a very rough smoke test
        assert!(elapsed < Duration::from_millis(100));
        
        let report = collector.into_report();
        assert_eq!(report.system_count(), 100);
    }

    #[test]
    fn deterministic_timing_format() {
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor("test", Phase::Update, vec![], vec![])).unwrap();
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        let mut collector = TelemetryCollector::new();
        execute_plan_noop(&plan, &mut collector);
        
        let report = collector.into_report();
        let dump = dump_timings(&report);
        
        // Check format is stable
        assert!(dump.starts_with("=== Telemetry Report ==="));
        assert!(dump.contains("Systems: 1"));
        assert!(dump.contains("Batches: 1"));
    }
}
