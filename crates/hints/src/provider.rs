//! Hint provider implementations.

use super::{Hint, HintContext, HintProvider};

/// Default hint provider
pub struct DefaultHintProvider;

impl HintProvider for DefaultHintProvider {
    fn provide(&self, _context: &HintContext) -> Vec<Hint> {
        vec![]
    }
    
    fn priority(&self) -> u8 {
        0
    }
    
    fn name(&self) -> &str {
        "default"
    }
}
