//! Timing records for telemetry.
//!
//! Simple in-memory records for tracking execution times.

use std::time::{Duration, Instant};

/// Timing record for a single system execution.
#[derive(Debug, Clone)]
pub struct SystemTimingRecord {
    /// System name.
    pub name: String,
    
    /// System phase.
    pub phase: String,
    
    /// Execution duration.
    pub duration: Duration,
    
    /// Batch index this system belongs to.
    pub batch_index: usize,
}

impl SystemTimingRecord {
    /// Create a new system timing record.
    pub fn new(name: String, phase: String, duration: Duration, batch_index: usize) -> Self {
        Self {
            name,
            phase,
            duration,
            batch_index,
        }
    }
}

/// Timing record for a batch execution.
#[derive(Debug, Clone)]
pub struct BatchTimingRecord {
    /// Batch index within its phase.
    pub index: usize,
    
    /// Phase name.
    pub phase: String,
    
    /// Number of systems in this batch.
    pub system_count: usize,
    
    /// Execution duration (sum of all systems or wall time).
    pub duration: Duration,
}

impl BatchTimingRecord {
    /// Create a new batch timing record.
    pub fn new(index: usize, phase: String, system_count: usize, duration: Duration) -> Self {
        Self {
            index,
            phase,
            system_count,
            duration,
        }
    }
}

/// A telemetry scope for measuring duration.
///
/// # Example
/// ```ignore
/// let scope = TelemetryScope::new("my_system");
/// // ... do work ...
/// let duration = scope.elapsed();
/// ```
#[derive(Debug)]
pub struct TelemetryScope {
    start: Instant,
    name: String,
}

impl TelemetryScope {
    /// Create a new telemetry scope.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            start: Instant::now(),
            name: name.into(),
        }
    }
    
    /// Get the elapsed duration.
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
    
    /// Get the scope name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn telemetry_scope_records_duration() {
        let scope = TelemetryScope::new("test");
        thread::sleep(Duration::from_millis(10));
        let duration = scope.elapsed();
        
        assert!(duration >= Duration::from_millis(10));
    }

    #[test]
    fn system_timing_record_stores_data() {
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

    #[test]
    fn batch_timing_record_stores_data() {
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
}
