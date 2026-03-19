//! Schedule batch representation.
//!
//! A batch is a group of systems that can execute in parallel
//! because they have no conflicting access.

use engene_runtime_contract::SystemDescriptor;

/// A batch of systems that can execute in parallel.
///
/// # Determinism Guarantee
/// Systems within a batch are ordered by registration order.
/// Batches within a phase are ordered by conflict resolution.
#[derive(Debug, Clone)]
pub struct ScheduleBatch {
    /// Index of this batch within its phase.
    index: usize,
    
    /// Systems in this batch.
    systems: Vec<SystemDescriptor>,
}

impl ScheduleBatch {
    /// Create a new empty batch.
    pub fn new(index: usize) -> Self {
        Self {
            index,
            systems: Vec::new(),
        }
    }
    
    /// Add a system to this batch (consumes the system).
    pub fn add(&mut self, system: SystemDescriptor) {
        self.systems.push(system);
    }
    
    /// Add a system reference to this batch (clones internally).
    ///
    /// Convenience method for adding from a reference.
    #[inline]
    pub fn add_ref(&mut self, system: &SystemDescriptor) {
        self.systems.push(system.clone());
    }
    
    /// Get the batch index.
    pub fn index(&self) -> usize {
        self.index
    }
    
    /// Get the systems in this batch.
    pub fn systems(&self) -> &[SystemDescriptor] {
        &self.systems
    }
    
    /// Get the number of systems in this batch.
    pub fn len(&self) -> usize {
        self.systems.len()
    }
    
    /// Check if this batch is empty.
    pub fn is_empty(&self) -> bool {
        self.systems.is_empty()
    }
    
    /// Check if this batch can accept the given system.
    ///
    /// A batch can accept a system if there are no conflicts
    /// with any system already in the batch.
    pub fn can_accept(&self, system: &SystemDescriptor) -> bool {
        for existing in &self.systems {
            if conflicts(existing, system) {
                return false;
            }
        }
        true
    }
}

/// Check if two systems have conflicting access.
///
/// # Conflict Rules
/// - read/read: No conflict
/// - read/write: Conflict
/// - write/read: Conflict
/// - write/write: Conflict
pub fn conflicts(a: &SystemDescriptor, b: &SystemDescriptor) -> bool {
    // Check if any component is accessed by both systems in a conflicting way
    
    // Check write/write conflicts
    for write_a in a.writes() {
        for write_b in b.writes() {
            if write_a.component_type() == write_b.component_type() {
                return true;
            }
        }
    }
    
    // Check read/write conflicts (a reads, b writes)
    for read_a in a.reads() {
        for write_b in b.writes() {
            if read_a.component_type() == write_b.component_type() {
                return true;
            }
        }
    }
    
    // Check write/read conflicts (a writes, b reads)
    for write_a in a.writes() {
        for read_b in b.reads() {
            if write_a.component_type() == read_b.component_type() {
                return true;
            }
        }
    }
    
    // No conflicts found
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use engene_runtime_contract::{AccessDescriptor, Phase, SystemId};
    use std::any::TypeId;

    fn test_descriptor(name: &'static str, reads: Vec<TypeId>, writes: Vec<TypeId>) -> SystemDescriptor {
        let id = SystemId::new(TypeId::of::<()>(), name);
        let read_access: Vec<_> = reads.into_iter()
            .map(|t| AccessDescriptor::read(t, "Component"))
            .collect();
        let write_access: Vec<_> = writes.into_iter()
            .map(|t| AccessDescriptor::write(t, "Component"))
            .collect();
        
        SystemDescriptor::new(id, Phase::Update, read_access, write_access, false, false)
    }

    #[test]
    fn batch_starts_empty() {
        let batch = ScheduleBatch::new(0);
        assert!(batch.is_empty());
        assert_eq!(batch.len(), 0);
    }

    #[test]
    fn batch_can_add_systems() {
        let mut batch = ScheduleBatch::new(0);
        let desc = test_descriptor("test", vec![], vec![]);
        batch.add(desc);
        assert_eq!(batch.len(), 1);
    }

    #[test]
    fn batch_can_accept_non_conflicting() {
        struct A;
        struct B;
        
        let mut batch = ScheduleBatch::new(0);
        let system_a = test_descriptor("a", vec![TypeId::of::<A>()], vec![]);
        batch.add(system_a.clone());
        
        // system_b reads B, no conflict
        let system_b = test_descriptor("b", vec![TypeId::of::<B>()], vec![]);
        assert!(batch.can_accept(&system_b));
    }

    #[test]
    fn batch_rejects_conflicting() {
        struct A;
        
        let mut batch = ScheduleBatch::new(0);
        let system_a = test_descriptor("a", vec![], vec![TypeId::of::<A>()]);
        batch.add(system_a.clone());
        
        // system_b writes A too, conflict
        let system_b = test_descriptor("b", vec![], vec![TypeId::of::<A>()]);
        assert!(!batch.can_accept(&system_b));
    }

    #[test]
    fn read_read_no_conflict() {
        struct A;
        
        let system_a = test_descriptor("a", vec![TypeId::of::<A>()], vec![]);
        let system_b = test_descriptor("b", vec![TypeId::of::<A>()], vec![]);
        
        assert!(!conflicts(&system_a, &system_b));
    }

    #[test]
    fn read_write_conflict() {
        struct A;
        
        let system_a = test_descriptor("a", vec![TypeId::of::<A>()], vec![]);
        let system_b = test_descriptor("b", vec![], vec![TypeId::of::<A>()]);
        
        assert!(conflicts(&system_a, &system_b));
    }

    #[test]
    fn write_write_conflict() {
        struct A;
        
        let system_a = test_descriptor("a", vec![], vec![TypeId::of::<A>()]);
        let system_b = test_descriptor("b", vec![], vec![TypeId::of::<A>()]);
        
        assert!(conflicts(&system_a, &system_b));
    }

    // ============================================================
    // Performance-Aware Tests
    // ============================================================

    #[test]
    fn l0_kernel_batch_conflict_check_is_fast() {
        // Conflict checking should be O(1) per pair, not O(n)
        let mut batch = ScheduleBatch::new(0);
        
        // Add 100 systems
        for i in 0..100 {
            let id = SystemId::new(TypeId::of::<()>(), Box::leak(format!("sys_{}", i).into_boxed_str()));
            let desc = SystemDescriptor::new(
                id,
                Phase::Update,
                vec![],
                vec![AccessDescriptor::write(TypeId::of::<()>(), Box::leak(format!("comp_{}", i).into_boxed_str()))],
                false,
                false,
            );
            batch.add(desc);
        }
        
        // Check conflict with new system
        let new_id = SystemId::new(TypeId::of::<()>(), "new");
        let new_system = SystemDescriptor::new(
            new_id,
            Phase::Update,
            vec![],
            vec![AccessDescriptor::write(TypeId::of::<()>(), "test")],
            false,
            false,
        );
        
        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let _ = batch.can_accept(&new_system);
        }
        let elapsed = start.elapsed();
        
        // 1000 checks against 100 systems should be < 5ms
        assert!(
            elapsed < std::time::Duration::from_millis(5),
            "Conflict check too slow: {:?}",
            elapsed
        );
    }

    #[test]
    fn l0_kernel_batch_empty_batch_accepts_instantly() {
        let batch = ScheduleBatch::new(0);
        
        let id = SystemId::new(TypeId::of::<()>(), "test");
        let system = SystemDescriptor::new(id, Phase::Update, vec![], vec![], false, false);
        
        let start = std::time::Instant::now();
        for _ in 0..10000 {
            let _ = batch.can_accept(&system);
        }
        let elapsed = start.elapsed();
        
        // 10000 empty batch checks should be < 1ms
        assert!(
            elapsed < std::time::Duration::from_millis(1),
            "Empty batch check too slow: {:?}",
            elapsed
        );
    }
}
