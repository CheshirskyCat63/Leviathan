//! Text dump utilities for schedule and telemetry.
//!
//! Simple, stable text format for debugging and verification.

use std::fmt::Write;

use engene_scheduler::SchedulePlan;
use crate::collector::TelemetryReport;

/// Dump a schedule plan to a string.
///
/// Format is stable and human-readable.
pub fn dump_plan(plan: &SchedulePlan) -> String {
    let mut output = String::new();
    
    writeln!(output, "=== Schedule Plan ===").unwrap();
    writeln!(output, "Systems: {}", plan.system_count()).unwrap();
    writeln!(output, "Batches: {}", plan.batch_count()).unwrap();
    writeln!(output).unwrap();
    
    for phase_group in plan.phases() {
        if phase_group.system_count() == 0 {
            continue;
        }
        
        writeln!(output, "Phase: {:?}", phase_group.phase()).unwrap();
        
        for batch in phase_group.batches() {
            writeln!(output, "  Batch {} ({} systems):", batch.index(), batch.len()).unwrap();
            
            for system in batch.systems() {
                writeln!(output, "    - {}", system.id().name()).unwrap();
            }
        }
        
        writeln!(output).unwrap();
    }
    
    output
}

/// Dump a telemetry report to a string.
///
/// Format is stable and human-readable.
pub fn dump_timings(report: &TelemetryReport) -> String {
    let mut output = String::new();
    
    writeln!(output, "=== Telemetry Report ===").unwrap();
    writeln!(output, "Systems: {}", report.system_count()).unwrap();
    writeln!(output, "Batches: {}", report.batch_count()).unwrap();
    
    if let Some(total) = report.total_duration() {
        writeln!(output, "Total Duration: {:?}", total).unwrap();
    }
    
    writeln!(output).unwrap();
    
    // Dump batch timings
    if !report.batches().is_empty() {
        writeln!(output, "Batch Timings:").unwrap();
        for batch in report.batches() {
            writeln!(
                output,
                "  Batch {} ({}): {:?} ({} systems)",
                batch.index,
                batch.phase,
                batch.duration,
                batch.system_count
            ).unwrap();
        }
        writeln!(output).unwrap();
    }
    
    // Dump system timings
    if !report.systems().is_empty() {
        writeln!(output, "System Timings:").unwrap();
        for system in report.systems() {
            writeln!(
                output,
                "  {} [{}]: {:?} (batch {})",
                system.name,
                system.phase,
                system.duration,
                system.batch_index
            ).unwrap();
        }
    }
    
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use engene_runtime_contract::{Phase, SystemDescriptor, SystemId, SystemRegistry};
    use engene_scheduler::ScheduleBuilder;
    use crate::timing::{BatchTimingRecord, SystemTimingRecord};
    use std::any::TypeId;
    use std::time::Duration;

    fn test_descriptor(name: &'static str, phase: Phase) -> SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        SystemDescriptor::new(id, phase, vec![], vec![], false, false)
    }

    #[test]
    fn timing_dump_is_stable() {
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor("sys_a", Phase::Update)).unwrap();
        registry.register(test_descriptor("sys_b", Phase::Simulation)).unwrap();
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        let dump1 = dump_plan(&plan);
        let dump2 = dump_plan(&plan);
        
        // Should be identical
        assert_eq!(dump1, dump2);
        
        // Should contain key information
        assert!(dump1.contains("sys_a"));
        assert!(dump1.contains("sys_b"));
        assert!(dump1.contains("Update"));
        assert!(dump1.contains("Simulation"));
    }

    #[test]
    fn telemetry_dump_is_stable() {
        let mut collector = crate::collector::TelemetryCollector::new();
        
        collector.record_system(SystemTimingRecord::new(
            "test".to_string(),
            "Update".to_string(),
            Duration::from_millis(5),
            0,
        ));
        
        collector.record_batch(BatchTimingRecord::new(
            0,
            "Update".to_string(),
            1,
            Duration::from_millis(5),
        ));
        
        let report = collector.into_report();
        
        let dump1 = dump_timings(&report);
        let dump2 = dump_timings(&report);
        
        // Should be identical
        assert_eq!(dump1, dump2);
        
        // Should contain key information
        assert!(dump1.contains("test"));
        assert!(dump1.contains("Update"));
        assert!(dump1.contains("5"));
    }

    #[test]
    fn dump_plan_shows_phase_order() {
        let mut registry = SystemRegistry::new();
        registry.register(test_descriptor("render", Phase::Render)).unwrap();
        registry.register(test_descriptor("pre", Phase::PreUpdate)).unwrap();
        registry.register(test_descriptor("update", Phase::Update)).unwrap();
        
        let builder = ScheduleBuilder::new(registry);
        let plan = builder.build();
        
        let dump = dump_plan(&plan);
        
        // Phases should appear in canonical order
        let pre_pos = dump.find("PreUpdate").unwrap();
        let update_pos = dump.find("Update").unwrap();
        let render_pos = dump.find("Render").unwrap();
        
        assert!(pre_pos < update_pos);
        assert!(update_pos < render_pos);
    }
}
