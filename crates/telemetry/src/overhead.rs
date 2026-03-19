//! Hot Path Overhead Discipline (ECR_05)
//!
//! Purpose: Enforce zero hidden overhead in hot paths.
//!
//! # What This Is
//! - HotSection: Marker for hot code sections
//! - AllocationRecord: Record of allocation events
//! - AllocationReport: In-memory report of allocations
//! - AllocationThreshold: Pass/fail thresholds
//!
//! # What This Is NOT
//! - NOT a heap profiler
//! - NOT a tracing framework
//! - NOT file-based logging
//! - NOT background thread monitoring
//!
//! # Modes
//! - Disabled (default): Near-zero overhead, no tracking
//! - Diagnostic: Allocation counting enabled

use std::time::Instant;

#[cfg(feature = "diagnostic")]
use std::cell::Cell;

/// Hot section marker.
///
/// Marks a code section as "hot" - critical path that must have
/// zero hidden allocations and bounded overhead.
///
/// # Example
/// ```ignore
/// let hot = HotSection::new("physics");
/// // ... hot path code ...
/// hot.finish();
/// ```
#[derive(Debug)]
pub struct HotSection {
    /// Section name.
    name: &'static str,
    /// Start time.
    start: Instant,
    /// Allocation counter (diagnostic mode only).
    #[cfg(feature = "diagnostic")]
    alloc_count: Cell<usize>,
    #[cfg(feature = "diagnostic")]
    realloc_count: Cell<usize>,
    #[cfg(feature = "diagnostic")]
    bytes_allocated: Cell<usize>,
}

impl HotSection {
    /// Create a new hot section marker.
    #[inline]
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            start: Instant::now(),
            #[cfg(feature = "diagnostic")]
            alloc_count: Cell::new(0),
            #[cfg(feature = "diagnostic")]
            realloc_count: Cell::new(0),
            #[cfg(feature = "diagnostic")]
            bytes_allocated: Cell::new(0),
        }
    }
    
    /// Record an allocation (diagnostic mode only).
    #[cfg(feature = "diagnostic")]
    #[inline]
    pub fn record_alloc(&self, bytes: usize) {
        self.alloc_count.set(self.alloc_count.get() + 1);
        self.bytes_allocated.set(self.bytes_allocated.get() + bytes);
    }
    
    /// Record a reallocation (diagnostic mode only).
    #[cfg(feature = "diagnostic")]
    #[inline]
    pub fn record_realloc(&self, bytes: usize) {
        self.realloc_count.set(self.realloc_count.get() + 1);
        self.bytes_allocated.set(self.bytes_allocated.get() + bytes);
    }
    
    /// Finish the hot section and produce a record.
    #[inline]
    pub fn finish(self) -> HotSectionRecord {
        let duration = self.start.elapsed();
        
        #[cfg(feature = "diagnostic")]
        {
            HotSectionRecord {
                name: self.name,
                duration,
                alloc_count: self.alloc_count.get(),
                realloc_count: self.realloc_count.get(),
                bytes_allocated: self.bytes_allocated.get(),
            }
        }
        
        #[cfg(not(feature = "diagnostic"))]
        {
            HotSectionRecord {
                name: self.name,
                duration,
                alloc_count: 0,
                realloc_count: 0,
                bytes_allocated: 0,
            }
        }
    }
    
    /// Get section name.
    #[inline]
    pub fn name(&self) -> &'static str {
        self.name
    }
}

/// Record of a hot section execution.
#[derive(Debug, Clone)]
pub struct HotSectionRecord {
    /// Section name.
    pub name: &'static str,
    /// Execution duration.
    pub duration: std::time::Duration,
    /// Number of allocations (diagnostic mode only).
    pub alloc_count: usize,
    /// Number of reallocations (diagnostic mode only).
    pub realloc_count: usize,
    /// Total bytes allocated (diagnostic mode only).
    pub bytes_allocated: usize,
}

impl HotSectionRecord {
    /// Check if this record passes a threshold.
    pub fn check_threshold(&self, threshold: &AllocationThreshold) -> Result<(), ThresholdViolation> {
        if self.alloc_count > threshold.max_allocs {
            return Err(ThresholdViolation {
                section: self.name,
                metric: "alloc_count",
                actual: self.alloc_count,
                limit: threshold.max_allocs,
            });
        }
        
        if self.realloc_count > threshold.max_reallocs {
            return Err(ThresholdViolation {
                section: self.name,
                metric: "realloc_count",
                actual: self.realloc_count,
                limit: threshold.max_reallocs,
            });
        }
        
        if self.bytes_allocated > threshold.max_bytes {
            return Err(ThresholdViolation {
                section: self.name,
                metric: "bytes_allocated",
                actual: self.bytes_allocated,
                limit: threshold.max_bytes,
            });
        }
        
        Ok(())
    }
}

/// Threshold for allocation checking.
#[derive(Debug, Clone)]
pub struct AllocationThreshold {
    /// Maximum allowed allocations.
    pub max_allocs: usize,
    /// Maximum allowed reallocations.
    pub max_reallocs: usize,
    /// Maximum allowed bytes allocated.
    pub max_bytes: usize,
}

impl AllocationThreshold {
    /// Create a zero-allocation threshold.
    pub fn zero() -> Self {
        Self {
            max_allocs: 0,
            max_reallocs: 0,
            max_bytes: 0,
        }
    }
    
    /// Create a threshold with specific limits.
    pub fn new(max_allocs: usize, max_reallocs: usize, max_bytes: usize) -> Self {
        Self {
            max_allocs,
            max_reallocs,
            max_bytes,
        }
    }
    
    /// Check a record against this threshold.
    pub fn check(&self, record: &HotSectionRecord) -> Result<(), ThresholdViolation> {
        record.check_threshold(self)
    }
}

/// Threshold violation error.
#[derive(Debug, Clone)]
pub struct ThresholdViolation {
    /// Section that violated.
    pub section: &'static str,
    /// Metric that violated.
    pub metric: &'static str,
    /// Actual value.
    pub actual: usize,
    /// Limit that was exceeded.
    pub limit: usize,
}

impl std::fmt::Display for ThresholdViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Threshold violation in '{}': {} = {}, limit = {}",
            self.section, self.metric, self.actual, self.limit
        )
    }
}

impl std::error::Error for ThresholdViolation {}

/// In-memory allocation report.
#[derive(Debug, Clone, Default)]
pub struct AllocationReport {
    /// Hot section records.
    pub sections: Vec<HotSectionRecord>,
}

impl AllocationReport {
    /// Create a new empty report.
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Add a section record.
    pub fn add(&mut self, record: HotSectionRecord) {
        self.sections.push(record);
    }
    
    /// Get total allocation count.
    pub fn total_allocs(&self) -> usize {
        self.sections.iter().map(|s| s.alloc_count).sum()
    }
    
    /// Get total reallocation count.
    pub fn total_reallocs(&self) -> usize {
        self.sections.iter().map(|s| s.realloc_count).sum()
    }
    
    /// Get total bytes allocated.
    pub fn total_bytes(&self) -> usize {
        self.sections.iter().map(|s| s.bytes_allocated).sum()
    }
    
    /// Get total duration.
    pub fn total_duration(&self) -> std::time::Duration {
        self.sections.iter().map(|s| s.duration).sum()
    }
    
    /// Check all sections against a threshold.
    pub fn check_threshold(&self, threshold: &AllocationThreshold) -> Result<(), Vec<ThresholdViolation>> {
        let violations: Vec<_> = self.sections.iter()
            .filter_map(|s| s.check_threshold(threshold).err())
            .collect();
        
        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
    
    /// Dump report as human-readable string.
    pub fn dump(&self) -> String {
        let mut output = String::new();
        output.push_str("=== Allocation Report ===\n");
        output.push_str(&format!("Sections: {}\n", self.sections.len()));
        output.push_str(&format!("Total allocs: {}\n", self.total_allocs()));
        output.push_str(&format!("Total reallocs: {}\n", self.total_reallocs()));
        output.push_str(&format!("Total bytes: {}\n", self.total_bytes()));
        output.push_str(&format!("Total duration: {:?}\n", self.total_duration()));
        output.push_str("\n--- Sections ---\n");
        
        for section in &self.sections {
            output.push_str(&format!(
                "{}: {} allocs, {} reallocs, {} bytes, {:?}\n",
                section.name,
                section.alloc_count,
                section.realloc_count,
                section.bytes_allocated,
                section.duration
            ));
        }
        
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hot_section_marker_compiles_and_runs() {
        let hot = HotSection::new("test");
        let record = hot.finish();
        
        assert_eq!(record.name, "test");
    }

    #[test]
    fn disabled_mode_has_no_records() {
        // When diagnostic feature is disabled, allocations are not tracked
        let hot = HotSection::new("test");
        let record = hot.finish();
        
        // In disabled mode, counts are always 0
        assert_eq!(record.alloc_count, 0);
        assert_eq!(record.realloc_count, 0);
        assert_eq!(record.bytes_allocated, 0);
    }

    #[test]
    fn allocation_report_has_expected_totals() {
        let mut report = AllocationReport::new();
        
        report.add(HotSectionRecord {
            name: "section1",
            duration: std::time::Duration::from_millis(1),
            alloc_count: 5,
            realloc_count: 2,
            bytes_allocated: 100,
        });
        
        report.add(HotSectionRecord {
            name: "section2",
            duration: std::time::Duration::from_millis(2),
            alloc_count: 3,
            realloc_count: 1,
            bytes_allocated: 50,
        });
        
        assert_eq!(report.total_allocs(), 8);
        assert_eq!(report.total_reallocs(), 3);
        assert_eq!(report.total_bytes(), 150);
        assert_eq!(report.sections.len(), 2);
    }

    #[test]
    fn threshold_passes_when_within_budget() {
        let threshold = AllocationThreshold::new(10, 5, 1000);
        
        let record = HotSectionRecord {
            name: "test",
            duration: std::time::Duration::from_millis(1),
            alloc_count: 5,
            realloc_count: 2,
            bytes_allocated: 100,
        };
        
        assert!(threshold.check(&record).is_ok());
    }

    #[test]
    fn threshold_fails_when_exceeded() {
        let threshold = AllocationThreshold::new(10, 5, 1000);
        
        let record = HotSectionRecord {
            name: "test",
            duration: std::time::Duration::from_millis(1),
            alloc_count: 15, // Exceeds limit
            realloc_count: 2,
            bytes_allocated: 100,
        };
        
        let result = threshold.check(&record);
        assert!(result.is_err());
        
        let violation = result.unwrap_err();
        assert_eq!(violation.section, "test");
        assert_eq!(violation.metric, "alloc_count");
        assert_eq!(violation.actual, 15);
        assert_eq!(violation.limit, 10);
    }

    #[test]
    fn zero_threshold_rejects_any_allocation() {
        let threshold = AllocationThreshold::zero();
        
        let record = HotSectionRecord {
            name: "test",
            duration: std::time::Duration::from_millis(1),
            alloc_count: 1,
            realloc_count: 0,
            bytes_allocated: 0,
        };
        
        assert!(threshold.check(&record).is_err());
    }

    #[test]
    fn report_dump_is_readable() {
        let mut report = AllocationReport::new();
        report.add(HotSectionRecord {
            name: "physics",
            duration: std::time::Duration::from_millis(1),
            alloc_count: 5,
            realloc_count: 2,
            bytes_allocated: 100,
        });
        
        let dump = report.dump();
        
        assert!(dump.contains("Allocation Report"));
        assert!(dump.contains("physics"));
        assert!(dump.contains("5 allocs"));
    }

    #[test]
    fn disabled_mode_overhead_smoke() {
        // Smoke test that disabled mode has minimal overhead
        let start = Instant::now();
        
        for _ in 0..1000 {
            let hot = HotSection::new("test");
            let _record = hot.finish();
        }
        
        let elapsed = start.elapsed();
        
        // 1000 hot section markers should be very fast
        assert!(elapsed < std::time::Duration::from_millis(10));
    }

    // ============================================================
    // Performance-Aware Tests
    // ============================================================

    #[test]
    fn l0_kernel_hot_section_disabled_mode_is_near_zero_cost() {
        // Disabled mode should add< 100ns per hot section
        let iterations = 10000;
        
        // Baseline: just a loop
        let start = Instant::now();
        for _ in 0..iterations {
            std::hint::black_box(());
        }
        let baseline = start.elapsed();
        
        // With hot section
        let start = Instant::now();
        for _ in 0..iterations {
            let hot = HotSection::new("test");
            let _ = std::hint::black_box(hot.finish());
        }
        let with_hot = start.elapsed();
        
        // Overhead should be < 100ns per iteration
        let overhead_ns = (with_hot.as_nanos() - baseline.as_nanos()) / iterations as u128;
        assert!(
            overhead_ns < 100,
            "Hot section overhead too high: {}ns per iteration",
            overhead_ns
        );
    }

    #[test]
    fn l0_kernel_hot_section_repeated_creation_no_growth() {
        // Repeated creation should not cause memory growth
        for _ in 0..10000 {
            let hot = HotSection::new("test");
            let record = hot.finish();
            // Verify record is valid
            assert_eq!(record.name, "test");
        }
        // If we get here without OOM, test passes
    }

    #[test]
    fn l0_kernel_allocation_report_aggregation_is_linear() {
        // Aggregation should be O(n) not O(n²)
        let mut report = AllocationReport::new();
        
        // Add 1000 sections
        for i in 0..1000 {
            report.add(HotSectionRecord {
                name: Box::leak(format!("section_{}", i).into_boxed_str()),
                duration: std::time::Duration::from_micros(1),
                alloc_count: 1,
                realloc_count: 0,
                bytes_allocated: 100,
            });
        }
        
        let start = Instant::now();
        for _ in 0..100 {
            let _ = report.total_allocs();
            let _ = report.total_bytes();
        }
        let elapsed = start.elapsed();
        
        // 100 aggregations of 1000 items should be < 5ms
        assert!(
            elapsed < std::time::Duration::from_millis(5),
            "Aggregation too slow: {:?}",
            elapsed
        );
    }
}

#[cfg(feature = "diagnostic")]
#[cfg(test)]
mod diagnostic_tests {
    use super::*;

    #[test]
    fn diagnostic_mode_counts_allocations() {
        let hot = HotSection::new("test");
        hot.record_alloc(100);
        hot.record_alloc(50);
        
        let record = hot.finish();
        
        assert_eq!(record.alloc_count, 2);
        assert_eq!(record.bytes_allocated, 150);
    }

    #[test]
    fn diagnostic_mode_counts_reallocations() {
        let hot = HotSection::new("test");
        hot.record_realloc(100);
        hot.record_realloc(50);
        
        let record = hot.finish();
        
        assert_eq!(record.realloc_count, 2);
        assert_eq!(record.bytes_allocated, 150);
    }
}
