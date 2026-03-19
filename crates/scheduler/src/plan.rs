//! Schedule plan representation.
//!
//! A plan is the complete execution schedule for all registered systems.
//! It groups systems by phase and batches within phases.
//!
//! # Determinism Guarantee
//! - Phases are stored in canonical order (Vec)
//! - HashMap is used only for O(1) lookup, NOT iteration
//! - Batch order within phase is stable (greedy first-match)
//! - System order within batch is registration order
//!
//! # Safety
//! DO NOT iterate over HashMap directly - use phases Vec for iteration.

use std::collections::HashMap;

use engene_runtime_contract::{Phase, SystemDescriptor};

use crate::batch::ScheduleBatch;

/// A phase group containing batches for that phase.
#[derive(Debug, Clone)]
pub struct PhaseGroup {
    /// The phase this group represents.
    phase: Phase,
    
    /// Batches within this phase.
    batches: Vec<ScheduleBatch>,
}

impl PhaseGroup {
    /// Create a new empty phase group.
    pub fn new(phase: Phase) -> Self {
        Self {
            phase,
            batches: Vec::new(),
        }
    }
    
    /// Get the phase.
    pub fn phase(&self) -> Phase {
        self.phase
    }
    
    /// Get the batches in this phase.
    pub fn batches(&self) -> &[ScheduleBatch] {
        &self.batches
    }
    
    /// Add a batch to this phase.
    pub fn add_batch(&mut self, batch: ScheduleBatch) {
        self.batches.push(batch);
    }
    
    /// Get the total number of systems in this phase.
    pub fn system_count(&self) -> usize {
        self.batches.iter().map(|b| b.len()).sum()
    }
}

/// The complete execution schedule.
///
/// # Determinism Guarantee
/// Given the same input registry in the same order,
/// the schedule will always be identical.
#[derive(Debug, Clone)]
pub struct SchedulePlan {
    /// Phase groups in canonical order.
    phases: Vec<PhaseGroup>,
    
    /// Quick lookup by phase.
    phase_map: HashMap<Phase, usize>,
}

impl SchedulePlan {
    /// Create a new empty plan.
    pub fn new() -> Self {
        let mut phases = Vec::new();
        let mut phase_map = HashMap::new();
        
        // Create phases in canonical order
        let canonical_phases = [
            Phase::PreUpdate,
            Phase::Update,
            Phase::PostUpdate,
            Phase::Simulation,
            Phase::Render,
        ];
        
        for (idx, phase) in canonical_phases.iter().enumerate() {
            phases.push(PhaseGroup::new(*phase));
            phase_map.insert(*phase, idx);
        }
        
        Self { phases, phase_map }
    }
    
    /// Get the phase group for a phase.
    pub fn get_phase(&self, phase: Phase) -> Option<&PhaseGroup> {
        self.phase_map.get(&phase).map(|&idx| &self.phases[idx])
    }
    
    /// Get all phases in canonical order.
    pub fn phases(&self) -> &[PhaseGroup] {
        &self.phases
    }
    
    /// Get the total number of systems in this plan.
    pub fn system_count(&self) -> usize {
        self.phases.iter().map(|p| p.system_count()).sum()
    }
    
    /// Get the total number of batches in this plan.
    pub fn batch_count(&self) -> usize {
        self.phases.iter().map(|p| p.batches.len()).sum()
    }
    
    /// Check if the plan is empty.
    pub fn is_empty(&self) -> bool {
        self.system_count() == 0
    }
    
    /// Add a batch to a phase.
    pub fn add_batch_to_phase(&mut self, phase: Phase, batch: ScheduleBatch) {
        if let Some(&idx) = self.phase_map.get(&phase) {
            self.phases[idx].add_batch(batch);
        }
    }
    
    /// Iterate over all batches in execution order.
    pub fn all_batches(&self) -> impl Iterator<Item = &ScheduleBatch> {
        self.phases.iter().flat_map(|p| p.batches.iter())
    }
    
    /// Iterate over all systems in execution order.
    pub fn all_systems(&self) -> impl Iterator<Item = &SystemDescriptor> {
        self.phases.iter()
            .flat_map(|p| p.batches.iter())
            .flat_map(|b| b.systems().iter())
    }
}

impl Default for SchedulePlan {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_starts_empty() {
        let plan = SchedulePlan::new();
        assert!(plan.is_empty());
        assert_eq!(plan.system_count(), 0);
        assert_eq!(plan.batch_count(), 0);
    }

    #[test]
    fn plan_has_all_phases() {
        let plan = SchedulePlan::new();
        assert_eq!(plan.phases().len(), 5);
        
        // Check canonical order
        assert_eq!(plan.phases()[0].phase(), Phase::PreUpdate);
        assert_eq!(plan.phases()[1].phase(), Phase::Update);
        assert_eq!(plan.phases()[2].phase(), Phase::PostUpdate);
        assert_eq!(plan.phases()[3].phase(), Phase::Simulation);
        assert_eq!(plan.phases()[4].phase(), Phase::Render);
    }

    #[test]
    fn plan_can_add_batches() {
        let mut plan = SchedulePlan::new();
        let batch = ScheduleBatch::new(0);
        
        plan.add_batch_to_phase(Phase::Update, batch);
        
        assert_eq!(plan.batch_count(), 1);
        assert!(plan.get_phase(Phase::Update).unwrap().batches().len() == 1);
    }

    #[test]
    fn plan_iterates_in_order() {
        let mut plan = SchedulePlan::new();
        
        // Add batch to each phase
        for (phase, name) in [
            (Phase::PreUpdate, "PreUpdate"),
            (Phase::Update, "Update"),
            (Phase::Simulation, "Simulation"),
        ] {
            let mut batch = ScheduleBatch::new(0);
            let id = engene_runtime_contract::SystemId::new(
                std::any::TypeId::of::<()>(),
                name,
            );
            let desc = engene_runtime_contract::SystemDescriptor::new(
                id,
                phase,
                vec![],
                vec![],
                false,
                false,
            );
            batch.add(desc);
            plan.add_batch_to_phase(phase, batch);
        }
        
        // Check iteration order matches canonical order
        let phases: Vec<_> = plan.all_systems()
            .map(|s| s.phase())
            .collect();
        
        assert_eq!(phases[0], Phase::PreUpdate);
        assert_eq!(phases[1], Phase::Update);
        assert_eq!(phases[2], Phase::Simulation);
    }
}
