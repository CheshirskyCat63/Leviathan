//! Leviathan Hints
//!
//! Hint and popup system.

/// Hint provider trait
pub mod provider;

/// Context analyzer
pub mod context;

/// Hint renderer
pub mod renderer;

/// Hint structure
#[derive(Debug, Clone)]
pub struct Hint {
    pub text: String,
    pub completion: String,
    pub description: String,
    pub category: HintCategory,
    pub priority: u8,
}

impl Hint {
    pub fn new(text: impl Into<String>, completion: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            completion: completion.into(),
            description: description.into(),
            category: HintCategory::Command,
            priority: 128,
        }
    }
}

/// Hint category
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HintCategory {
    Command,
    Parameter,
    Value,
    History,
    Error,
}

/// Hint provider trait
pub trait HintProvider: Send + Sync {
    fn provide(&self, context: &HintContext) -> Vec<Hint>;
    fn priority(&self) -> u8;
    fn name(&self) -> &str;
}

/// Hint context
#[derive(Debug, Clone)]
pub enum HintContext {
    AppName,
    ObjectName { app: String },
    ActionName { app: String, object: String },
    Value { app: String, object: String, action: String },
    AfterSpace { partial: String },
}

/// Hint system
pub struct HintSystem {
    providers: Vec<Box<dyn HintProvider>>,
}

impl HintSystem {
    pub fn new() -> Self {
        Self { providers: Vec::new() }
    }
    
    pub fn register(&mut self, provider: Box<dyn HintProvider>) {
        self.providers.push(provider);
    }
    
    pub fn generate(&self, context: &HintContext) -> Vec<Hint> {
        let mut hints: Vec<Hint> = self.providers
            .iter()
            .flat_map(|p| p.provide(context))
            .collect();
        
        hints.sort_by(|a, b| b.priority.cmp(&a.priority));
        hints
    }
}

impl Default for HintSystem {
    fn default() -> Self {
        Self::new()
    }
}
