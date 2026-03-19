//! Execution shim for demo systems.
//!
//! A minimal executor that runs systems and collects timing.
//! NOT a production executor, just for demonstrating the vertical slice.
//!
//! # Demo-Only
//!
//! This module contains demo-only code for testing and validation.
//! It is NOT part of the frozen public API and may change without notice.

use std::time::Instant;

use engene_scheduler::SchedulePlan;

use crate::collector::TelemetryCollector;
use crate::timing::{BatchTimingRecord, SystemTimingRecord};

/// A demo system function type.
///
/// # Demo-Only
/// This type is for testing only and is not part of the production API.
pub type DemoSystemFn = fn();

/// Execute a schedule plan with demo systems.
///
/// # Demo-Only
/// This function is for testing and demonstration only.
/// It is NOT part of the production API.
///
/// This is a minimal execution shim for demonstrating the vertical slice.
/// It does NOT provide:
/// - Real multithreading
/// - Worker pool
/// - Work stealing
/// - Adaptive scheduling
///
/// It DOES provide:
/// - Deterministic execution order
/// - Per-system timing
/// - Per-batch timing
/// - Total execution timing
pub fn execute_plan_with_demo_systems(
    plan: &SchedulePlan,
    systems: &[DemoSystemFn],
    collector: &mut TelemetryCollector,
) {
    collector.start();
    
    let mut system_index = 0;
    
    // Iterate over phases in order
    for phase_group in plan.phases() {
        let phase_name = format!("{:?}", phase_group.phase());
        
        // Iterate over batches in this phase
        for batch in phase_group.batches() {
            let batch_start = Instant::now();
            let batch_index = batch.index();
            let system_count = batch.len();
            
            // Execute each system in the batch
            for descriptor in batch.systems() {
                let system_start = Instant::now();
                
                // Execute the demo system if available
                if system_index < systems.len() {
                    systems[system_index]();
                    system_index += 1;
                }
                
                let duration = system_start.elapsed();
                
                collector.record_system(SystemTimingRecord::new(
                    descriptor.id().name().to_string(),
                    phase_name.clone(),
                    duration,
                    batch_index,
                ));
            }
            
            let batch_duration = batch_start.elapsed();
            
            collector.record_batch(BatchTimingRecord::new(
                batch_index,
                phase_name.clone(),
                system_count,
                batch_duration,
            ));
        }
    }
    
    collector.stop();
}

/// Execute a schedule plan with no-op systems.
///
/// # Demo-Only
/// This function is for testing and benchmarking only.
/// It is NOT part of the production API.
///
/// Useful for testing and benchmarking the schedule infrastructure.
pub fn execute_plan_noop(plan: &SchedulePlan, collector: &mut TelemetryCollector) {
    collector.start();
    
    // Iterate over phases in order
    for phase_group in plan.phases() {
        let phase_name = format!("{:?}", phase_group.phase());
        
        // Iterate over batches in this phase
        for batch in phase_group.batches() {
            let batch_start = Instant::now();
            let batch_index = batch.index();
            let system_count = batch.len();
            
            // Execute each system (no-op)
            for descriptor in batch.systems() {
                let system_start = Instant::now();
                
                // No-op execution
                std::hint::black_box(());
                
                let duration = system_start.elapsed();
                
                collector.record_system(SystemTimingRecord::new(
                    descriptor.id().name().to_string(),
                    phase_name.clone(),
                    duration,
                    batch_index,
                ));
            }
            
            let batch_duration = batch_start.elapsed();
            
            collector.record_batch(BatchTimingRecord::new(
                batch_index,
                phase_name.clone(),
                system_count,
                batch_duration,
            ));
        }
    }
    
    collector.stop();
}

#[cfg(test)]
mod tests {
    use super::*;
    use engene_runtime_contract::{Phase, SystemDescriptor, SystemId, SystemRegistry};
    use engene_scheduler::ScheduleBuilder;
    use std::any::TypeId;
    use std::time::Duration;

    fn test_descriptor(name: &'static str, phase: Phase) -> SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        SystemDescriptor::new(id, phase, vec![], vec![], false, false)
    }

    #[test]
    fn schedule_execution_produces_timing_report() {
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor("sys_a", Phase::Update)).unwrap();
        registry.register(test_descriptor("sys_b", Phase::Update)).unwrap();
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        let mut collector = TelemetryCollector::new();
        execute_plan_noop(&plan, &mut collector);
        
        let report = collector.into_report();
        
        assert_eq!(report.system_count(), 2);
        assert!(report.total_duration().is_some());
    }

    #[test]
    fn execution_with_demo_systems() {
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor("sys_a", Phase::Update)).unwrap();
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        let mut collector = TelemetryCollector::new();
        
        // Demo system that does a small sleep
        fn demo_system() {
            std::thread::sleep(Duration::from_millis(1));
        }
        
        execute_plan_with_demo_systems(&plan, &[demo_system], &mut collector);
        
        let report = collector.into_report();
        
        assert_eq!(report.system_count(), 1);
        assert!(report.systems()[0].duration >= Duration::from_millis(1));
    }
}
