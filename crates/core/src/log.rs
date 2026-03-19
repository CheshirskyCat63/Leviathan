//! Logging utilities for Leviathan.

/// Log level
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// Logger trait
pub trait Logger: Send + Sync {
    fn log(&self, level: Level, message: &str);
}

/// Default logger
pub struct DefaultLogger;

impl Logger for DefaultLogger {
    fn log(&self, level: Level, message: &str) {
        println!("[{:?}] {}", level, message);
    }
}
