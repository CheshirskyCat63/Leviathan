//! Kernel Atomic Tests - Telemetry
//!
//! Level: L0 (unit/atomics)
//! Domain: kernel/telemetry
//! Speed: quick
//!
//! Tests the fundamental contracts of the telemetry system.

#![cfg(test)]

use engene_telemetry::{
    AllocationReport, AllocationThreshold, BatchTimingRecord, HotSection,
    HotSectionRecord, SystemTimingRecord, TelemetryCollector, TelemetryReport,
    TelemetryScope, ThresholdViolation,
};
use std::time::Duration;

// ============================================================
// TelemetryScope Tests
// ============================================================

#[test]
fn l0_kernel_scope_creates_with_name() {
    let scope = TelemetryScope::new("test");
    assert_eq!(scope.name(), "test");
}

#[test]
fn l0_kernel_scope_records_elapsed_time() {
    let scope = TelemetryScope::new("test");
    std::thread::sleep(Duration::from_millis(1));
    let elapsed = scope.elapsed();
    
    assert!(elapsed >= Duration::from_millis(1));
}

// ============================================================
// SystemTimingRecord Tests
// ============================================================

#[test]
fn l0_kernel_system_timing_stores_data() {
    let record = SystemTimingRecord::new(
        "physics".to_string(),
        "Simulation".to_string(),
        Duration::from_millis(5),
        0,
    );
    
    assert_eq!(record.name, "physics");
    assert_eq!(record.phase, "Simulation");
    assert_eq!(record.duration, Duration::from_millis(5));
    assert_eq!(record.batch_index, 0);
}

// ============================================================
// BatchTimingRecord Tests
// ============================================================

#[test]
fn l0_kernel_batch_timing_stores_data() {
    let record = BatchTimingRecord::new(
        0,
        "Simulation".to_string(),
        3,
        Duration::from_millis(15),
    );
    
    assert_eq!(record.index, 0);
    assert_eq!(record.phase, "Simulation");
    assert_eq!(record.system_count, 3);
    assert_eq!(record.duration, Duration::from_millis(15));
}

// ============================================================
// TelemetryCollector Tests
// ============================================================

#[test]
fn l0_kernel_collector_creates_empty() {
    let collector = TelemetryCollector::new();
    assert!(collector.systems().is_empty());
    assert!(collector.batches().is_empty());
}

#[test]
fn l0_kernel_collector_records_systems() {
    let mut collector = TelemetryCollector::new();
    
    collector.record_system(SystemTimingRecord::new(
        "sys_a".to_string(),
        "Update".to_string(),
        Duration::from_millis(1),
        0,
    ));
    
    assert_eq!(collector.systems().len(), 1);
}

#[test]
fn l0_kernel_collector_records_batches() {
    let mut collector = TelemetryCollector::new();
    
    collector.record_batch(BatchTimingRecord::new(
        0,
        "Update".to_string(),
        2,
        Duration::from_millis(2),
    ));
    
    assert_eq!(collector.batches().len(), 1);
}

#[test]
fn l0_kernel_collector_clears_all() {
    let mut collector = TelemetryCollector::new();
    
    collector.record_system(SystemTimingRecord::new(
        "test".to_string(),
        "Update".to_string(),
        Duration::from_millis(1),
        0,
    ));
    
    collector.clear();
    
    assert!(collector.systems().is_empty());
}

#[test]
fn l0_kernel_collector_converts_to_report() {
    let mut collector = TelemetryCollector::new();
    
    collector.record_system(SystemTimingRecord::new(
        "test".to_string(),
        "Update".to_string(),
        Duration::from_millis(1),
        0,
    ));
    
    let report = collector.into_report();
    
    assert_eq!(report.system_count(), 1);
}

// ============================================================
// TelemetryReport Tests
// ============================================================

#[test]
fn l0_kernel_report_is_empty_when_no_data() {
    let report = TelemetryReport::from(TelemetryCollector::new());
    
    assert!(report.is_empty());
    assert_eq!(report.system_count(), 0);
    assert_eq!(report.batch_count(), 0);
}

#[test]
fn l0_kernel_report_counts_systems() {
    let mut collector = TelemetryCollector::new();
    
    collector.record_system(SystemTimingRecord::new(
        "a".to_string(),
        "Update".to_string(),
        Duration::from_millis(1),
        0,
    ));
    collector.record_system(SystemTimingRecord::new(
        "b".to_string(),
        "Update".to_string(),
        Duration::from_millis(1),
        0,
    ));
    
    let report = collector.into_report();
    
    assert_eq!(report.system_count(), 2);
}

// ============================================================
// HotSection Tests
// ============================================================

#[test]
fn l0_kernel_hot_section_creates_with_name() {
    let hot = HotSection::new("physics");
    assert_eq!(hot.name(), "physics");
}

#[test]
fn l0_kernel_hot_section_finish_produces_record() {
    let hot = HotSection::new("test");
    let record = hot.finish();
    
    assert_eq!(record.name, "test");
}

#[test]
fn l0_kernel_hot_section_records_duration() {
    let hot = HotSection::new("test");
    std::thread::sleep(Duration::from_millis(1));
    let record = hot.finish();
    
    assert!(record.duration >= Duration::from_millis(1));
}

// ============================================================
// HotSectionRecord Tests
// ============================================================

#[test]
fn l0_kernel_hot_section_record_zero_allocs_by_default() {
    let record = HotSectionRecord {
        name: "test",
        duration: Duration::from_millis(1),
        alloc_count: 0,
        realloc_count: 0,
        bytes_allocated: 0,
    };
    
    assert_eq!(record.alloc_count, 0);
    assert_eq!(record.realloc_count, 0);
    assert_eq!(record.bytes_allocated, 0);
}

// ============================================================
// AllocationThreshold Tests
// ============================================================

#[test]
fn l0_kernel_threshold_zero_rejects_any_allocation() {
    let threshold = AllocationThreshold::zero();
    
    let record = HotSectionRecord {
        name: "test",
        duration: Duration::from_millis(1),
        alloc_count: 1,
        realloc_count: 0,
        bytes_allocated: 0,
    };
    
    assert!(threshold.check(&record).is_err());
}

#[test]
fn l0_kernel_threshold_accepts_within_budget() {
    let threshold = AllocationThreshold::new(10, 5, 1000);
    
    let record = HotSectionRecord {
        name: "test",
        duration: Duration::from_millis(1),
        alloc_count: 5,
        realloc_count: 2,
        bytes_allocated: 100,
    };
    
    assert!(threshold.check(&record).is_ok());
}

#[test]
fn l0_kernel_threshold_rejects_over_budget() {
    let threshold = AllocationThreshold::new(10, 5, 1000);
    
    let record = HotSectionRecord {
        name: "test",
        duration: Duration::from_millis(1),
        alloc_count: 15, // Over limit
        realloc_count: 2,
        bytes_allocated: 100,
    };
    
    assert!(threshold.check(&record).is_err());
}

// ============================================================
// ThresholdViolation Tests
// ============================================================

#[test]
fn l0_kernel_violation_display_is_readable() {
    let violation = ThresholdViolation {
        section: "physics",
        metric: "alloc_count",
        actual: 15,
        limit: 10,
    };
    
    let display = violation.to_string();
    
    assert!(display.contains("physics"));
    assert!(display.contains("alloc_count"));
    assert!(display.contains("15"));
    assert!(display.contains("10"));
}

// ============================================================
// AllocationReport Tests
// ============================================================

#[test]
fn l0_kernel_report_creates_empty() {
    let report = AllocationReport::new();
    assert!(report.sections.is_empty());
}

#[test]
fn l0_kernel_report_adds_sections() {
    let mut report = AllocationReport::new();
    
    report.add(HotSectionRecord {
        name: "section1",
        duration: Duration::from_millis(1),
        alloc_count: 5,
        realloc_count: 2,
        bytes_allocated: 100,
    });
    
    assert_eq!(report.sections.len(), 1);
}

#[test]
fn l0_kernel_report_aggregates_totals() {
    let mut report = AllocationReport::new();
    
    report.add(HotSectionRecord {
        name: "a",
        duration: Duration::from_millis(1),
        alloc_count: 5,
        realloc_count: 2,
        bytes_allocated: 100,
    });
    
    report.add(HotSectionRecord {
        name: "b",
        duration: Duration::from_millis(1),
        alloc_count: 3,
        realloc_count: 1,
        bytes_allocated: 50,
    });
    
    assert_eq!(report.total_allocs(), 8);
    assert_eq!(report.total_reallocs(), 3);
    assert_eq!(report.total_bytes(), 150);
}

#[test]
fn l0_kernel_report_dump_is_readable() {
    let mut report = AllocationReport::new();
    
    report.add(HotSectionRecord {
        name: "physics",
        duration: Duration::from_millis(1),
        alloc_count: 5,
        realloc_count: 2,
        bytes_allocated: 100,
    });
    
    let dump = report.dump();
    
    assert!(dump.contains("Allocation Report"));
    assert!(dump.contains("physics"));
    assert!(dump.contains("5 allocs"));
}
