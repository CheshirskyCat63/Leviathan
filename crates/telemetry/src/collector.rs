//! Telemetry collector and report.
//!
//! In-memory collection of timing data.

use std::time::{Duration, Instant};

use crate::timing::{BatchTimingRecord, SystemTimingRecord};

/// In-memory telemetry collector.
///
/// Collects timing records for systems and batches.
/// No global state, explicitly passed to execution.
#[derive(Debug, Default)]
pub struct TelemetryCollector {
    /// System timing records.
    systems: Vec<SystemTimingRecord>,
    
    /// Batch timing records.
    batches: Vec<BatchTimingRecord>,
    
    /// Total execution start time.
    start: Option<Instant>,
    
    /// Total execution duration.
    total_duration: Option<Duration>,
}

impl TelemetryCollector {
    /// Create a new empty collector.
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Start tracking total execution time.
    pub fn start(&mut self) {
        self.start = Some(Instant::now());
    }
    
    /// Stop tracking total execution time.
    pub fn stop(&mut self) {
        if let Some(start) = self.start {
            self.total_duration = Some(start.elapsed());
        }
    }
    
    /// Record a system timing.
    pub fn record_system(&mut self, record: SystemTimingRecord) {
        self.systems.push(record);
    }
    
    /// Record a batch timing.
    pub fn record_batch(&mut self, record: BatchTimingRecord) {
        self.batches.push(record);
    }
    
    /// Get all system timings.
    pub fn systems(&self) -> &[SystemTimingRecord] {
        &self.systems
    }
    
    /// Get all batch timings.
    pub fn batches(&self) -> &[BatchTimingRecord] {
        &self.batches
    }
    
    /// Get total execution duration.
    pub fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }
    
    /// Clear all records.
    pub fn clear(&mut self) {
        self.systems.clear();
        self.batches.clear();
        self.start = None;
        self.total_duration = None;
    }
    
    /// Convert to a report.
    pub fn into_report(self) -> TelemetryReport {
        TelemetryReport {
            systems: self.systems,
            batches: self.batches,
            total_duration: self.total_duration,
        }
    }
}

/// Telemetry report containing all timing data.
#[derive(Debug, Clone)]
pub struct TelemetryReport {
    /// System timing records.
    systems: Vec<SystemTimingRecord>,
    
    /// Batch timing records.
    batches: Vec<BatchTimingRecord>,
    
    /// Total execution duration.
    total_duration: Option<Duration>,
}

impl TelemetryReport {
    /// Get all system timings.
    pub fn systems(&self) -> &[SystemTimingRecord] {
        &self.systems
    }
    
    /// Get all batch timings.
    pub fn batches(&self) -> &[BatchTimingRecord] {
        &self.batches
    }
    
    /// Get total execution duration.
    pub fn total_duration(&self) -> Option<Duration> {
        self.total_duration
    }
    
    /// Check if the report is empty.
    pub fn is_empty(&self) -> bool {
        self.systems.is_empty() && self.batches.is_empty()
    }
    
    /// Get the number of system records.
    pub fn system_count(&self) -> usize {
        self.systems.len()
    }
    
    /// Get the number of batch records.
    pub fn batch_count(&self) -> usize {
        self.batches.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn collector_stores_system_timings() {
        let mut collector = TelemetryCollector::new();
        
        collector.record_system(SystemTimingRecord::new(
            "system_a".to_string(),
            "Update".to_string(),
            Duration::from_millis(5),
            0,
        ));
        
        collector.record_system(SystemTimingRecord::new(
            "system_b".to_string(),
            "Update".to_string(),
            Duration::from_millis(3),
            0,
        ));
        
        assert_eq!(collector.systems().len(), 2);
    }

    #[test]
    fn collector_stores_batch_timings() {
        let mut collector = TelemetryCollector::new();
        
        collector.record_batch(BatchTimingRecord::new(
            0,
            "Update".to_string(),
            2,
            Duration::from_millis(8),
        ));
        
        assert_eq!(collector.batches().len(), 1);
    }

    #[test]
    fn telemetry_report_has_total_duration() {
        let mut collector = TelemetryCollector::new();
        collector.start();
        thread::sleep(Duration::from_millis(10));
        collector.stop();
        
        let report = collector.into_report();
        
        assert!(report.total_duration().is_some());
        assert!(report.total_duration().unwrap() >= Duration::from_millis(10));
    }

    #[test]
    fn empty_plan_produces_valid_empty_report() {
        let collector = TelemetryCollector::new();
        let report = collector.into_report();
        
        assert!(report.is_empty());
        assert_eq!(report.system_count(), 0);
        assert_eq!(report.batch_count(), 0);
        assert!(report.total_duration().is_none());
    }
}
