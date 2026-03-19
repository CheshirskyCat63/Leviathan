//! Command parser module.

use super::Error;

/// Parse result
pub struct ParseResult {
    pub tokens: Vec<String>,
}

/// Parse a command string
pub fn parse(input: &str) -> Result<ParseResult, Error> {
    // TODO: Implement
    Ok(ParseResult { tokens: vec![] })
}
