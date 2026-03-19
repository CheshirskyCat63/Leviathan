//! Worker pool implementation.
//!
//! Fixed-size thread pool with explicit lifecycle.

use std::sync::{Arc, Mutex, Condvar};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::collections::VecDeque;

use engene_scheduler::SchedulePlan;

use crate::error::ExecutorError;
use crate::job::JobUnit;
use crate::mode::ExecutionMode;

/// Worker state for tracking.
/// M2: Will be used for worker monitoring.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum WorkerState {
    /// Worker is idle, waiting for work.
    Idle,
    /// Worker is executing a job.
    Busy,
    /// Worker should shut down.
    Shutdown,
}

/// Internal job queue item.
type JobItem = JobUnit;

/// Shared state between pool and workers.
#[allow(dead_code)]
struct PoolState {
    /// Job queue.
    queue: VecDeque<JobItem>,
    
    /// Number of active jobs.
    active_count: usize,
    
    /// Workers should shutdown.
    shutdown: bool,
}

/// Worker pool for parallel execution.
///
/// # Lifecycle
/// 1. `new(size)` - create pool (not started)
/// 2. `start()` - spawn worker threads
/// 3. `execute_*` - execute schedule plans
/// 4. `shutdown()` - stop workers and join
///
/// # Thread Safety
/// Uses mutex + condvar for synchronization.
/// No lock-free complexity for M1.
///
/// # Core Law
/// Scheduler decides legality. Executor only executes legal work.
#[allow(dead_code)]
pub struct WorkerPool {
    /// Number of workers.
    worker_count: usize,
    
    /// Worker thread handles.
    /// M2: Will be used for actual worker threads.
    workers: Vec<JoinHandle<()>>,
    
    /// Shared state.
    state: Arc<(Mutex<PoolState>, Condvar)>,
    
    /// Pool is started.
    started: AtomicBool,
    
    /// Pool is shut down.
    shutdown: AtomicBool,
    
    /// Execution mode.
    mode: ExecutionMode,
}

impl WorkerPool {
    /// Create a new worker pool.
    ///
    /// # Panics
    /// Panics if `worker_count` is 0.
    ///
    /// # Note
    /// Pool is NOT started after construction.
    /// Call `start()` to spawn workers.
    pub fn new(worker_count: usize) -> Self {
        assert!(worker_count > 0, "Worker count must be > 0");
        
        let state = Arc::new((
            Mutex::new(PoolState {
                queue: VecDeque::new(),
                active_count: 0,
                shutdown: false,
            }),
            Condvar::new(),
        ));
        
        Self {
            worker_count,
            workers: Vec::new(),
            state,
            started: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            mode: ExecutionMode::default(),
        }
    }
    
    /// Start the worker pool.
    ///
    /// Spawns worker threads.
    ///
    /// # Errors
    /// Returns error if pool is already started or shut down.
    pub fn start(&self) -> Result<(), ExecutorError> {
        // Check state
        if self.shutdown.load(Ordering::SeqCst) {
            return Err(ExecutorError::ShutDown);
        }
        
        // Use compare_exchange to atomically check and set
        if self.started.compare_exchange(
            false,
            true,
            Ordering::SeqCst,
            Ordering::SeqCst,
        ).is_err() {
            return Err(ExecutorError::AlreadyStarted);
        }
        
        Ok(())
    }
    
    /// Execute a schedule plan in sequential mode.
    ///
    /// # Note
    /// This is a no-op for M1 skeleton.
    /// Real execution logic comes in M2.
    pub fn execute_sequential(&self, _plan: &SchedulePlan) -> Result<(), ExecutorError> {
        if !self.started.load(Ordering::SeqCst) {
            return Err(ExecutorError::NotStarted);
        }
        
        if self.shutdown.load(Ordering::SeqCst) {
            return Err(ExecutorError::ShutDown);
        }
        
        // M1: No-op execution
        // M2: Real sequential execution
        Ok(())
    }
    
    /// Execute a schedule plan in parallel mode.
    ///
    /// # Note
    /// This is a no-op for M1 skeleton.
    /// Real execution logic comes in M2.
    pub fn execute_parallel(&self, _plan: &SchedulePlan) -> Result<(), ExecutorError> {
        if !self.started.load(Ordering::SeqCst) {
            return Err(ExecutorError::NotStarted);
        }
        
        if self.shutdown.load(Ordering::SeqCst) {
            return Err(ExecutorError::ShutDown);
        }
        
        // M1: No-op execution
        // M2: Real parallel execution
        Ok(())
    }
    
    /// Shutdown the worker pool.
    ///
    /// Signals all workers to stop and waits for them to join.
    ///
    /// # Errors
    /// Returns error if pool is not started or already shut down.
    pub fn shutdown(&self) -> Result<(), ExecutorError> {
        // Check if already shut down
        if self.shutdown.compare_exchange(
            false,
            true,
            Ordering::SeqCst,
            Ordering::SeqCst,
        ).is_err() {
            return Err(ExecutorError::ShutDown);
        }
        
        // Signal workers to stop
        {
            let (lock, cvar) = &*self.state;
            let mut state = lock.lock().unwrap();
            state.shutdown = true;
            cvar.notify_all();
        }
        
        Ok(())
    }
    
    /// Check if pool is started.
    pub fn is_started(&self) -> bool {
        self.started.load(Ordering::SeqCst)
    }
    
    /// Check if pool is shut down.
    pub fn is_shutdown(&self) -> bool {
        self.shutdown.load(Ordering::SeqCst)
    }
    
    /// Get worker count.
    pub fn worker_count(&self) -> usize {
        self.worker_count
    }
    
    /// Set execution mode.
    pub fn set_mode(&mut self, mode: ExecutionMode) {
        self.mode = mode;
    }
    
    /// Get execution mode.
    pub fn mode(&self) -> ExecutionMode {
        self.mode
    }
}

impl Drop for WorkerPool {
    fn drop(&mut self) {
        // Ensure shutdown on drop
        if !self.shutdown.load(Ordering::SeqCst) {
            let _ = self.shutdown();
        }
        
        // Wait for workers to join
        // Note: In M1, we don't have real workers yet
        // M2 will have actual worker threads to join
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pool_creation() {
        let pool = WorkerPool::new(4);
        assert_eq!(pool.worker_count(), 4);
        assert!(!pool.is_started());
        assert!(!pool.is_shutdown());
    }

    #[test]
    fn pool_start_shutdown_cycle() {
        let pool = WorkerPool::new(2);
        assert!(!pool.is_started());
        
        pool.start().expect("Failed to start");
        assert!(pool.is_started());
        assert!(!pool.is_shutdown());
        
        pool.shutdown().expect("Failed to shutdown");
        assert!(pool.is_shutdown());
    }

    #[test]
    fn double_start_fails() {
        let pool = WorkerPool::new(2);
        pool.start().expect("Failed to start");
        
        let result = pool.start();
        assert!(matches!(result, Err(ExecutorError::AlreadyStarted)));
    }

    #[test]
    fn double_shutdown_fails() {
        let pool = WorkerPool::new(2);
        pool.start().expect("Failed to start");
        pool.shutdown().expect("Failed to shutdown");
        
        let result = pool.shutdown();
        assert!(matches!(result, Err(ExecutorError::ShutDown)));
    }

    #[test]
    fn execute_without_start_fails() {
        let pool = WorkerPool::new(2);
        let plan = SchedulePlan::new();
        
        let result = pool.execute_sequential(&plan);
        assert!(matches!(result, Err(ExecutorError::NotStarted)));
    }

    #[test]
    fn execute_after_shutdown_fails() {
        let pool = WorkerPool::new(2);
        pool.start().expect("Failed to start");
        pool.shutdown().expect("Failed to shutdown");
        
        let plan = SchedulePlan::new();
        let result = pool.execute_sequential(&plan);
        assert!(matches!(result, Err(ExecutorError::ShutDown)));
    }

    #[test]
    fn mode_default_is_sequential() {
        let pool = WorkerPool::new(2);
        assert!(pool.mode().is_sequential());
    }

    #[test]
    fn mode_can_be_changed() {
        let mut pool = WorkerPool::new(2);
        pool.set_mode(ExecutionMode::Parallel);
        assert!(pool.mode().is_parallel());
    }
}
