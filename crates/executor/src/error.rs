//! Executor error types.

use std::fmt;

/// Error type for executor operations.
#[derive(Debug)]
pub enum ExecutorError {
    /// Pool is not started.
    NotStarted,
    
    /// Pool is already started.
    AlreadyStarted,
    
    /// Pool is shut down.
    ShutDown,
    
    /// Worker thread panicked.
    WorkerPanic {
        /// Worker ID.
        worker_id: usize,
        /// Error message.
        message: String,
    },
    
    /// System execution failed.
    SystemFailed {
        /// System name.
        system: String,
        /// Error message.
        message: String,
    },
    
    /// Batch execution failed.
    BatchFailed {
        /// Batch index.
        batch_index: usize,
        /// Number of failed systems.
        failed_count: usize,
    },
    
    /// Internal synchronization error.
    SyncError(String),
}

impl fmt::Display for ExecutorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExecutorError::NotStarted => write!(f, "Worker pool is not started"),
            ExecutorError::AlreadyStarted => write!(f, "Worker pool is already started"),
            ExecutorError::ShutDown => write!(f, "Worker pool is shut down"),
            ExecutorError::WorkerPanic { worker_id, message } => {
                write!(f, "Worker {} panicked: {}", worker_id, message)
            }
            ExecutorError::SystemFailed { system, message } => {
                write!(f, "System '{}' failed: {}", system, message)
            }
            ExecutorError::BatchFailed { batch_index, failed_count } => {
                write!(f, "Batch {} failed with {} system errors", batch_index, failed_count)
            }
            ExecutorError::SyncError(msg) => {
                write!(f, "Synchronization error: {}", msg)
            }
        }
    }
}

impl std::error::Error for ExecutorError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display_works() {
        let err = ExecutorError::NotStarted;
        assert!(err.to_string().contains("not started"));
        
        let err = ExecutorError::WorkerPanic {
            worker_id: 3,
            message: "test panic".to_string(),
        };
        assert!(err.to_string().contains("Worker 3"));
        assert!(err.to_string().contains("test panic"));
    }
}
