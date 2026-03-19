//! Leviathan CLI
//!
//! Command-line interface.

pub mod args;
pub mod output;

pub struct Cli {
    // TODO: Implement
}

impl Cli {
    pub fn new() -> Self {
        Self {}
    }
    
    pub fn run(&mut self) -> i32 {
        0
    }
}

impl Default for Cli {
    fn default() -> Self {
        Self::new()
    }
}
