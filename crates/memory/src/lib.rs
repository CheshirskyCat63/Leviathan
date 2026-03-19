//! Leviathan Memory
//!
//! Memory management and allocation.

/// Allocation strategy
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllocationStrategy {
    System,
    Arena,
    Pool,
    Custom,
}

/// Memory statistics
#[derive(Debug, Clone, Default)]
pub struct MemoryStats {
    pub total_allocated: usize,
    pub total_freed: usize,
    pub current_usage: usize,
    pub peak_usage: usize,
}

/// Memory manager
pub struct MemoryManager {
    strategy: AllocationStrategy,
    stats: MemoryStats,
}

impl MemoryManager {
    pub fn new(strategy: AllocationStrategy) -> Self {
        Self {
            strategy,
            stats: MemoryStats::default(),
        }
    }
    
    pub fn stats(&self) -> &MemoryStats {
        &self.stats
    }
    
    pub fn strategy(&self) -> AllocationStrategy {
        self.strategy
    }
}

impl Default for MemoryManager {
    fn default() -> Self {
        Self::new(AllocationStrategy::System)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ============================================================
    // AllocationStrategy Tests
    // ============================================================

    #[test]
    fn l0_kernel_allocation_strategy_system_variant_exists() {
        let strategy = AllocationStrategy::System;
        assert_eq!(strategy, AllocationStrategy::System);
    }

    #[test]
    fn l0_kernel_allocation_strategy_arena_variant_exists() {
        let strategy = AllocationStrategy::Arena;
        assert_eq!(strategy, AllocationStrategy::Arena);
    }

    #[test]
    fn l0_kernel_allocation_strategy_pool_variant_exists() {
        let strategy = AllocationStrategy::Pool;
        assert_eq!(strategy, AllocationStrategy::Pool);
    }

    #[test]
    fn l0_kernel_allocation_strategy_custom_variant_exists() {
        let strategy = AllocationStrategy::Custom;
        assert_eq!(strategy, AllocationStrategy::Custom);
    }

    #[test]
    fn l0_kernel_allocation_strategy_equality_works() {
        assert_eq!(AllocationStrategy::System, AllocationStrategy::System);
        assert_ne!(AllocationStrategy::System, AllocationStrategy::Arena);
    }

    #[test]
    fn l0_kernel_allocation_strategy_debug_format_readable() {
        let strategy = AllocationStrategy::Arena;
        let debug = format!("{:?}", strategy);
        assert!(debug.contains("Arena"));
    }

    #[test]
    fn l0_kernel_allocation_strategy_clone_works() {
        let strategy = AllocationStrategy::Pool;
        let cloned = strategy.clone();
        assert_eq!(strategy, cloned);
    }

    #[test]
    fn l0_kernel_allocation_strategy_copy_works() {
        let strategy = AllocationStrategy::Custom;
        let copied: AllocationStrategy = strategy;
        assert_eq!(strategy, copied);
    }

    // ============================================================
    // MemoryStats Tests
    // ============================================================

    #[test]
    fn l0_kernel_memory_stats_default_is_zero() {
        let stats = MemoryStats::default();
        assert_eq!(stats.total_allocated, 0);
        assert_eq!(stats.total_freed, 0);
        assert_eq!(stats.current_usage, 0);
        assert_eq!(stats.peak_usage, 0);
    }

    #[test]
    fn l0_kernel_memory_stats_clone_works() {
        let mut stats = MemoryStats::default();
        stats.total_allocated = 100;
        
        let cloned = stats.clone();
        assert_eq!(cloned.total_allocated, 100);
    }

    #[test]
    fn l0_kernel_memory_stats_debug_format_readable() {
        let stats = MemoryStats::default();
        let debug = format!("{:?}", stats);
        assert!(debug.contains("total_allocated"));
    }

    // ============================================================
    // MemoryManager Tests
    // ============================================================

    #[test]
    fn l0_kernel_memory_manager_creates_with_strategy() {
        let manager = MemoryManager::new(AllocationStrategy::Arena);
        assert_eq!(manager.strategy(), AllocationStrategy::Arena);
    }

    #[test]
    fn l0_kernel_memory_manager_default_uses_system_strategy() {
        let manager = MemoryManager::default();
        assert_eq!(manager.strategy(), AllocationStrategy::System);
    }

    #[test]
    fn l0_kernel_memory_manager_stats_returns_reference() {
        let manager = MemoryManager::new(AllocationStrategy::Pool);
        let stats = manager.stats();
        
        assert_eq!(stats.total_allocated, 0);
        assert_eq!(stats.current_usage, 0);
    }

    #[test]
    fn l0_kernel_memory_manager_strategy_returns_correct_value() {
        let strategies = [
            AllocationStrategy::System,
            AllocationStrategy::Arena,
            AllocationStrategy::Pool,
            AllocationStrategy::Custom,
        ];
        
        for strategy in strategies {
            let manager = MemoryManager::new(strategy);
            assert_eq!(manager.strategy(), strategy);
        }
    }
}
