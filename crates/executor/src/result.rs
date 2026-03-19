//! Batch execution result types.

use std::fmt;

/// Result of executing a single system.
#[derive(Debug, Clone)]
pub struct SystemResult {
    /// System name.
    pub name: &'static str,
    
    /// Batch index.
    pub batch_index: usize,
    
    /// Phase.
    pub phase: String,
    
    /// Execution succeeded.
    pub success: bool,
    
    /// Error message if failed.
    pub error: Option<String>,
}

impl SystemResult {
    /// Create a successful result.
    pub fn success(name: &'static str, batch_index: usize, phase: String) -> Self {
        Self {
            name,
            batch_index,
            phase,
            success: true,
            error: None,
        }
    }
    
    /// Create a failed result.
    pub fn failure(name: &'static str, batch_index: usize, phase: String, error: String) -> Self {
        Self {
            name,
            batch_index,
            phase,
            success: false,
            error: Some(error),
        }
    }
}

/// Result of executing a batch.
#[derive(Debug, Clone)]
pub struct BatchResult {
    /// Batch index.
    pub index: usize,
    
    /// Phase name.
    pub phase: String,
    
    /// Number of systems in batch.
    pub system_count: usize,
    
    /// Number of successful systems.
    pub success_count: usize,
    
    /// Number of failed systems.
    pub failed_count: usize,
    
    /// Individual system results.
    pub systems: Vec<SystemResult>,
}

impl BatchResult {
    /// Create a new batch result.
    pub fn new(index: usize, phase: String, system_count: usize) -> Self {
        Self {
            index,
            phase,
            system_count,
            success_count: 0,
            failed_count: 0,
            systems: Vec::new(),
        }
    }
    
    /// Add a system result.
    pub fn add(&mut self, result: SystemResult) {
        if result.success {
            self.success_count += 1;
        } else {
            self.failed_count += 1;
        }
        self.systems.push(result);
    }
    
    /// Check if batch is fully successful.
    pub fn is_success(&self) -> bool {
        self.failed_count == 0
    }
    
    /// Check if batch has failures.
    pub fn has_failures(&self) -> bool {
        self.failed_count > 0
    }
}

/// Result of executing a phase.
#[derive(Debug, Clone)]
pub struct PhaseResult {
    /// Phase name.
    pub name: String,
    
    /// Number of batches.
    pub batch_count: usize,
    
    /// Number of systems.
    pub system_count: usize,
    
    /// Batch results.
    pub batches: Vec<BatchResult>,
}

impl PhaseResult {
    /// Create a new phase result.
    pub fn new(name: String) -> Self {
        Self {
            name,
            batch_count: 0,
            system_count: 0,
            batches: Vec::new(),
        }
    }
    
    /// Add a batch result.
    pub fn add(&mut self, result: BatchResult) {
        self.batch_count += 1;
        self.system_count += result.system_count;
        self.batches.push(result);
    }
    
    /// Check if phase is fully successful.
    pub fn is_success(&self) -> bool {
        self.batches.iter().all(|b| b.is_success())
    }
}

/// Result of executing a complete schedule plan.
#[derive(Debug, Clone)]
pub struct ExecutionResult {
    /// Total number of phases executed.
    pub phase_count: usize,
    
    /// Total number of batches executed.
    pub batch_count: usize,
    
    /// Total number of systems executed.
    pub system_count: usize,
    
    /// Number of successful systems.
    pub success_count: usize,
    
    /// Number of failed systems.
    pub failed_count: usize,
    
    /// Phase results.
    pub phases: Vec<PhaseResult>,
    
    /// Execution was successful (no failures).
    pub success: bool,
    
    /// First failure context (if any).
    pub first_failure: Option<FailureContext>,
}

impl ExecutionResult {
    /// Create a new empty execution result.
    pub fn new() -> Self {
        Self {
            phase_count: 0,
            batch_count: 0,
            system_count: 0,
            success_count: 0,
            failed_count: 0,
            phases: Vec::new(),
            success: true,
            first_failure: None,
        }
    }
    
    /// Clear and reuse this result (reduces allocations in hot path).
    ///
    /// # Use Case
    /// When executing the same plan repeatedly, call clear() to reuse
    /// the allocated Vec capacity instead of creating new ExecutionResult.
    #[inline]
    pub fn clear(&mut self) {
        self.phase_count = 0;
        self.batch_count = 0;
        self.system_count = 0;
        self.success_count = 0;
        self.failed_count = 0;
        self.phases.clear();
        self.success = true;
        self.first_failure = None;
    }
    
    /// Add a phase result.
    pub fn add(&mut self, result: PhaseResult) {
        self.phase_count += 1;
        self.batch_count += result.batch_count;
        self.system_count += result.system_count;
        
        for batch in &result.batches {
            self.success_count += batch.success_count;
            self.failed_count += batch.failed_count;
            
            // Record first failure
            if batch.has_failures() && self.first_failure.is_none() {
                if let Some(failed_system) = batch.systems.iter().find(|s| !s.success) {
                    self.first_failure = Some(FailureContext {
                        system: failed_system.name,
                        batch_index: failed_system.batch_index,
                        phase: failed_system.phase.clone(),
                        error: failed_system.error.clone(),
                    });
                }
            }
        }
        
        if !result.is_success() {
            self.success = false;
        }
        
        self.phases.push(result);
    }
    
    /// Check if execution was successful.
    pub fn is_success(&self) -> bool {
        self.success
    }
    
    /// Check if execution had failures.
    pub fn has_failures(&self) -> bool {
        self.failed_count > 0
    }
}

impl Default for ExecutionResult {
    fn default() -> Self {
        Self::new()
    }
}

/// Context of the first failure.
#[derive(Debug, Clone)]
pub struct FailureContext {
    /// System that failed.
    pub system: &'static str,
    
    /// Batch index.
    pub batch_index: usize,
    
    /// Phase name.
    pub phase: String,
    
    /// Error message.
    pub error: Option<String>,
}

impl fmt::Display for FailureContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "System '{}' failed in batch {} (phase {})",
            self.system, self.batch_index, self.phase
        )?;
        if let Some(ref error) = self.error {
            write!(f, ": {}", error)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_result_success() {
        let result = SystemResult::success("test", 0, "Update".to_string());
        assert!(result.success);
        assert!(result.error.is_none());
    }

    #[test]
    fn system_result_failure() {
        let result = SystemResult::failure("test", 0, "Update".to_string(), "error".to_string());
        assert!(!result.success);
        assert!(result.error.is_some());
    }

    #[test]
    fn batch_result_tracks_counts() {
        let mut batch = BatchResult::new(0, "Update".to_string(), 3);
        batch.add(SystemResult::success("a", 0, "Update".to_string()));
        batch.add(SystemResult::success("b", 0, "Update".to_string()));
        batch.add(SystemResult::failure("c", 0, "Update".to_string(), "err".to_string()));
        
        assert_eq!(batch.system_count, 3);
        assert_eq!(batch.success_count, 2);
        assert_eq!(batch.failed_count, 1);
        assert!(!batch.is_success());
    }

    #[test]
    fn execution_result_aggregates() {
        let mut exec = ExecutionResult::new();
        
        let mut phase = PhaseResult::new("Update".to_string());
        let mut batch = BatchResult::new(0, "Update".to_string(), 2);
        batch.add(SystemResult::success("a", 0, "Update".to_string()));
        batch.add(SystemResult::success("b", 0, "Update".to_string()));
        phase.add(batch);
        exec.add(phase);
        
        assert!(exec.is_success());
        assert_eq!(exec.system_count, 2);
    }

    #[test]
    fn execution_result_captures_first_failure() {
        let mut exec = ExecutionResult::new();
        
        let mut phase = PhaseResult::new("Update".to_string());
        let mut batch = BatchResult::new(0, "Update".to_string(), 2);
        batch.add(SystemResult::failure("a", 0, "Update".to_string(), "err1".to_string()));
        batch.add(SystemResult::failure("b", 0, "Update".to_string(), "err2".to_string()));
        phase.add(batch);
        exec.add(phase);
        
        assert!(!exec.is_success());
        assert!(exec.first_failure.is_some());
        assert_eq!(exec.first_failure.unwrap().system, "a");
    }
}
