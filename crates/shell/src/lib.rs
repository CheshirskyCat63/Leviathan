//! Leviathan Shell
//!
//! Shell language engine.

/// Command parser
pub mod parser;

/// Token model
pub mod token;

/// Command executor
pub mod executor;

/// Command history
pub mod history;

/// Shell engine
pub struct Shell {
    // TODO: Implement
}

impl Shell {
    pub fn new() -> Self {
        Self {}
    }
    
    /// Execute a command
    pub fn execute(&mut self, command: &str) -> Result<String, Error> {
        // TODO: Implement
        Ok(format!("Executed: {}", command))
    }
}

impl Default for Shell {
    fn default() -> Self {
        Self::new()
    }
}

/// Shell error
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Parse error: {0}")]
    Parse(String),
    
    #[error("Execution error: {0}")]
    Execution(String),
}
