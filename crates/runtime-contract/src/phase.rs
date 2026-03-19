//! Execution phase definition.
//!
//! Minimal phase enumeration for first slice.
//! No ordering constraints, no dependencies between phases.

/// Execution phase for system scheduling.
///
/// Systems are grouped by phase for ordered execution.
/// Within a phase, systems may execute in parallel if their
/// access patterns permit.
///
/// # First Slice Scope
/// - Only 5 phases defined
/// - No ordering constraints encoded
/// - No phase dependencies
/// - No custom phases
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum Phase {
    /// Pre-update phase for preparation work.
    /// Runs before main update.
    PreUpdate,
    
    /// Main update phase for core logic.
    /// Most game systems run here.
    #[default]
    Update,
    
    /// Post-update phase for cleanup work.
    /// Runs after main update.
    PostUpdate,
    
    /// Simulation phase for physics and AI.
    /// Runs after post-update.
    Simulation,
    
    /// Render phase for drawing.
    /// Runs last.
    Render,
}

impl Phase {
    /// Returns a human-readable name for this phase.
    pub const fn name(&self) -> &'static str {
        match self {
            Phase::PreUpdate => "pre_update",
            Phase::Update => "update",
            Phase::PostUpdate => "post_update",
            Phase::Simulation => "simulation",
            Phase::Render => "render",
        }
    }
}

