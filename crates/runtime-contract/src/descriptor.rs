//! System descriptor definition.
//!
//! Complete description of a system's contract.
//! This is the core type for the ECR contract system.

use std::any::TypeId;
use crate::{AccessDescriptor, Phase, SystemId};

/// Complete descriptor for a system's execution contract.
///
/// This type captures everything the scheduler needs to know
/// about a system for safe parallel execution.
///
/// # First Slice Scope
/// - Only id, phase, reads, writes, parallel, hot
/// - No deterministic flag (deferred to ECR_07)
/// - No before/after ordering (deferred)
/// - No domain model (deferred)
/// - No main-thread constraint (deferred)
/// - No metadata export (deferred)
///
/// # Invariants
/// - A system cannot both read and write the same component
///   (this would be redundant - write implies read access)
/// - reads and writes must be sorted for deterministic comparison
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemDescriptor {
    /// Unique identifier for this system.
    id: SystemId,
    
    /// Execution phase for this system.
    phase: Phase,
    
    /// Components this system reads.
    /// Sorted for deterministic comparison.
    reads: Vec<AccessDescriptor>,
    
    /// Components this system writes.
    /// Sorted for deterministic comparison.
    writes: Vec<AccessDescriptor>,
    
    /// Whether this system can run in parallel with other systems.
    parallel: bool,
    
    /// Whether this system is on the hot path.
    /// Hot systems are prioritized for optimization.
    hot: bool,
}

impl SystemDescriptor {
    /// Create a new system descriptor.
    ///
    /// # Arguments
    /// * `id` - Unique system identifier
    /// * `phase` - Execution phase
    /// * `reads` - Components to read (will be sorted)
    /// * `writes` - Components to write (will be sorted)
    /// * `parallel` - Can run in parallel
    /// * `hot` - Is on hot path
    ///
    /// # Panics
    /// Panics if the same component appears in both reads and writes.
    pub fn new(
        id: SystemId,
        phase: Phase,
        mut reads: Vec<AccessDescriptor>,
        mut writes: Vec<AccessDescriptor>,
        parallel: bool,
        hot: bool,
    ) -> Self {
        // Sort for deterministic comparison
        reads.sort();
        writes.sort();
        
        // Validate no overlap between reads and writes
        // (write implies read, so having both is redundant)
        for read in &reads {
            for write in &writes {
                assert_ne!(
                    read.component_type(),
                    write.component_type(),
                    "System {} has redundant read/write for component {}",
                    id.name(),
                    read.component_name()
                );
            }
        }
        
        Self {
            id,
            phase,
            reads,
            writes,
            parallel,
            hot,
        }
    }
    
    /// Get the system identifier.
    pub const fn id(&self) -> SystemId {
        self.id
    }
    
    /// Get the execution phase.
    pub const fn phase(&self) -> Phase {
        self.phase
    }
    
    /// Get the read accesses.
    pub fn reads(&self) -> &[AccessDescriptor] {
        &self.reads
    }
    
    /// Get the write accesses.
    pub fn writes(&self) -> &[AccessDescriptor] {
        &self.writes
    }
    
    /// Check if this system can run in parallel.
    pub const fn is_parallel(&self) -> bool {
        self.parallel
    }
    
    /// Check if this system is on the hot path.
    pub const fn is_hot(&self) -> bool {
        self.hot
    }
    
    /// Get the total number of component accesses.
    pub fn access_count(&self) -> usize {
        self.reads.len() + self.writes.len()
    }
    
    /// Check if this system accesses a specific component.
    pub fn accesses_component(&self, component_type: TypeId) -> bool {
        self.reads.iter().any(|a| a.component_type() == component_type)
            || self.writes.iter().any(|a| a.component_type() == component_type)
    }
    
    /// Check if this system writes to a specific component.
    pub fn writes_component(&self, component_type: TypeId) -> bool {
        self.writes.iter().any(|a| a.component_type() == component_type)
    }
    
    /// Check if this system reads from a specific component.
    pub fn reads_component(&self, component_type: TypeId) -> bool {
        self.reads.iter().any(|a| a.component_type() == component_type)
    }
}

impl std::hash::Hash for SystemDescriptor {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // Hash by id only - id is unique
        self.id.hash(state);
    }
}
