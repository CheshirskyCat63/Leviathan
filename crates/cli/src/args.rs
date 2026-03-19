//! Argument parsing for Leviathan CLI.

/// Parsed arguments
pub struct Args {
    pub command: Option<String>,
}

impl Args {
    pub fn parse(_args: &[String]) -> Self {
        Self { command: None }
    }
}
