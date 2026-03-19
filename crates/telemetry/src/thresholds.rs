//! Performance Thresholds
//!
//! Enforceable performance contracts for the engine.
//! These thresholds are used by certification tests to fail on regression.

/// Maximum allowed tick budget in microseconds.
/// 60 FPS = 16.67ms, we budget 1ms for executor overhead.
pub const MAX_TICK_BUDGET_US: u64 = 1_000;

/// Maximum latency for no-change path in microseconds.
/// No-change should be nearly free.
pub const MAX_NO_CHANGE_LATENCY_US: u64 = 100;

/// Maximum latency for small-dirty path in microseconds.
/// Small-dirty should be significantly faster than full rebuild.
pub const MAX_SMALL_DIRTY_LATENCY_US: u64 = 500;

/// Maximum allocations per tick in hot path.
/// Zero allocations is the goal for no-change.
pub const MAX_ALLOC_PER_TICK: u64 = 10;

/// Maximum jitter in microseconds.
/// Jitter indicates unstable execution.
pub const MAX_JITTER_US: u64 = 500;

/// Scaling ratio threshold.
/// 10x input should not cause > 15x slowdown.
pub const MAX_SCALING_RATIO: u64 = 15;

/// Number of iterations for stability tests.
pub const STABILITY_ITERATIONS: usize = 1000;

/// Number of warmup iterations.
pub const WARMUP_ITERATIONS: usize = 10;

/// Performance threshold violation error.
#[derive(Debug, Clone)]
pub struct ThresholdViolation {
    pub name: &'static str,
    pub actual: u64,
    pub limit: u64,
    pub unit: &'static str,
}

impl std::fmt::Display for ThresholdViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Threshold violation: {} = {} {} (limit: {} {})",
            self.name, self.actual, self.unit, self.limit, self.unit
        )
    }
}

impl std::error::Error for ThresholdViolation {}

/// Check if a value exceeds threshold.
pub fn check_threshold(
    name: &'static str,
    actual: u64,
    limit: u64,
    unit: &'static str,
) -> Result<(), ThresholdViolation> {
    if actual > limit {
        Err(ThresholdViolation {
            name,
            actual,
            limit,
            unit,
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l0_kernel_threshold_check_passes_under_limit() {
        let result = check_threshold("test", 50, 100, "us");
        assert!(result.is_ok());
    }

    #[test]
    fn l0_kernel_threshold_check_fails_over_limit() {
        let result = check_threshold("test", 150, 100, "us");
        assert!(result.is_err());
    }

    #[test]
    fn l0_kernel_threshold_violation_display_readable() {
        let violation = ThresholdViolation {
            name: "latency",
            actual: 150,
            limit: 100,
            unit: "us",
        };
        
        let display = violation.to_string();
        assert!(display.contains("latency"));
        assert!(display.contains("150"));
        assert!(display.contains("100"));
    }

    #[test]
    fn l0_kernel_threshold_constants_are_reasonable() {
        // Tick budget should be < 10ms
        assert!(MAX_TICK_BUDGET_US < 10_000);
        
        // No-change should be < 1ms
        assert!(MAX_NO_CHANGE_LATENCY_US < 1_000);
        
        // Small-dirty should be < 5ms
        assert!(MAX_SMALL_DIRTY_LATENCY_US < 5_000);
        
        // Scaling should be sub-quadratic
        assert!(MAX_SCALING_RATIO < 20);
    }
}
