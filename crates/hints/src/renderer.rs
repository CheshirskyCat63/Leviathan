//! Hint renderer for Leviathan.

use super::Hint;

/// Render hints for display
pub fn render(hints: &[Hint]) -> String {
    hints
        .iter()
        .map(|h| format!("  {:20} {}", h.completion, h.description))
        .collect::<Vec<_>>()
        .join("\n")
}
