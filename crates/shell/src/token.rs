//! Token model for Leviathan Shell.

/// Token types
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Trigger,
    Dot,
    Identifier(String),
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
    Space,
}
