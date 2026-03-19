//! Execution mode selection.

/// Execution mode for schedule execution.
///
/// # Modes
/// - Sequential: Single-threaded, deterministic execution
/// - Parallel: Multi-threaded execution within batches
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExecutionMode {
    /// Sequential execution (default).
    ///
    /// All systems run on a single thread in order.
    /// Guaranteed deterministic.
    #[default]
    Sequential,
    
    /// Parallel execution within batches.
    ///
    /// Systems within a batch run in parallel.
    /// Batches and phases still execute in order.
    Parallel,
}

impl ExecutionMode {
    /// Check if this is sequential mode.
    pub fn is_sequential(&self) -> bool {
        matches!(self, ExecutionMode::Sequential)
    }
    
    /// Check if this is parallel mode.
    pub fn is_parallel(&self) -> bool {
        matches!(self, ExecutionMode::Parallel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_sequential() {
        let mode = ExecutionMode::default();
        assert!(mode.is_sequential());
        assert!(!mode.is_parallel());
    }

    #[test]
    fn parallel_mode_detected() {
        let mode = ExecutionMode::Parallel;
        assert!(!mode.is_sequential());
        assert!(mode.is_parallel());
    }
}
