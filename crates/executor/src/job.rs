//! Job unit model.
//!
//! A job unit is the minimal executable unit for the worker pool.

use engene_runtime_contract::{Phase, SystemDescriptor};

/// A job unit for execution.
///
/// # What This Is
/// - Reference to a system descriptor
/// - Batch and phase identity
/// - Minimal context for execution
///
/// # What This Is NOT
/// - NOT a scheduler decision
/// - NOT a conflict resolver
/// - NOT a policy holder
#[derive(Debug, Clone)]
pub struct JobUnit {
    /// System to execute.
    system: SystemDescriptor,
    
    /// Batch index within phase.
    batch_index: usize,
    
    /// Phase this job belongs to.
    phase: Phase,
}

impl JobUnit {
    /// Create a new job unit.
    pub fn new(system: SystemDescriptor, batch_index: usize, phase: Phase) -> Self {
        Self {
            system,
            batch_index,
            phase,
        }
    }
    
    /// Get the system descriptor.
    pub fn system(&self) -> &SystemDescriptor {
        &self.system
    }
    
    /// Get the batch index.
    pub fn batch_index(&self) -> usize {
        self.batch_index
    }
    
    /// Get the phase.
    pub fn phase(&self) -> Phase {
        self.phase
    }
    
    /// Get the system name.
    pub fn name(&self) -> &'static str {
        self.system.id().name()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engene_runtime_contract::{SystemId, SystemDescriptor};
    use std::any::TypeId;

    fn test_descriptor(name: &'static str, phase: Phase) -> SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        SystemDescriptor::new(id, phase, vec![], vec![], false, false)
    }

    #[test]
    fn job_unit_stores_data() {
        let desc = test_descriptor("test", Phase::Update);
        let job = JobUnit::new(desc, 0, Phase::Update);
        
        assert_eq!(job.name(), "test");
        assert_eq!(job.batch_index(), 0);
        assert_eq!(job.phase(), Phase::Update);
    }

    #[test]
    fn job_unit_clones() {
        let desc = test_descriptor("test", Phase::Update);
        let job = JobUnit::new(desc, 0, Phase::Update);
        let cloned = job.clone();
        
        assert_eq!(job.name(), cloned.name());
    }
}
