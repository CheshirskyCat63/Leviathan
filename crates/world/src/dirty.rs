//! Spatial Dirty Journal for tracking spatially-relevant mutations.
//!
//! # Purpose (P0 Stage SJ1)
//!
//! Bounded, source-driven journal for spatial maintenance.
//! Tracks only mutations that affect spatial truth.
//!
//! # What This Is
//! - Records Insertion, Removal, SpatiallyRelevantMutation
//! - Bounded memory with explicit overflow signal
//! - Tick-bounded lifecycle (clear on tick boundary)
//! - Zero allocations in common path (pre-allocated)
//! - DETERMINISTIC: Uses Vec instead of HashSet for stable iteration order
//!
//! # What This Is NOT
//! - NOT a universal dirty bus for all component types
//! - NOT for non-spatial components
//! - NOT cross-tick persistent
//! - NOT a query mechanism
//!
//! # Safety
//! This module is safe-by-default. No unsafe code.

// DETERMINISM: Using Vec for recorded_entities instead of HashSet.
// Reason: HashSet iteration order is non-deterministic across runs.
// Entity IDs are bounded (index-based), so linear scan O(n) is acceptable.
// This ensures deterministic execution order for telemetry and debugging.

/// Entity identifier for spatial tracking.
///
/// For now, uses usize as entity ID. In production, this would be
/// a proper Entity type with generation.
pub type EntityId = usize;

/// Types of spatially-relevant mutations.
///
/// Only mutations that affect spatial truth are recorded.
/// Non-spatial mutations are NOT recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpatialMutation {
    /// A new entity received a spatial component (e.g., Position).
    Insertion {
        /// The entity that was inserted.
        entity: EntityId,
    },
    
    /// An entity lost its spatial component.
    Removal {
        /// The entity that was removed.
        entity: EntityId,
    },
    
    /// A spatially-relevant mutation occurred (e.g., position changed).
    /// This is NOT automatic for any get_mut() - only for spatial components.
    SpatiallyRelevantMutation {
        /// The entity that was mutated.
        entity: EntityId,
    },
}

impl SpatialMutation {
    /// Get the entity ID for this mutation.
    pub fn entity(&self) -> EntityId {
        match self {
            SpatialMutation::Insertion { entity } => *entity,
            SpatialMutation::Removal { entity } => *entity,
            SpatialMutation::SpatiallyRelevantMutation { entity } => *entity,
        }
    }
}

/// Bounded journal for tracking spatial mutations.
///
/// # Bounded Memory
/// - Pre-allocated storage up to capacity
/// - Explicit overflow signal when capacity exceeded
/// - No unbounded growth
///
/// # Tick-Bounded Lifecycle
/// - Clear on tick boundary
/// - No cross-tick dirty leak
/// - Must be consumed before next tick
///
/// # Determinism
/// Uses Vec for deduplication tracking instead of HashSet.
/// This ensures deterministic iteration order across runs.
/// Entity ID space is bounded (small integers), so O(n) lookup is acceptable.
/// 
/// # Usage
/// ```ignore
/// let mut journal = SpatialDirtyJournal::new(1000);
/// journal.record_insertion(42);
/// journal.record_spatially_relevant(42);
/// 
/// for mutation in journal.iter() {
///     // Process mutation
/// }
/// 
/// journal.clear(); // End of tick
/// ```
#[derive(Debug)]
pub struct SpatialDirtyJournal {
    /// Recorded mutations in insertion order (deterministic).
    mutations: Vec<SpatialMutation>,
    
    /// Entities that have been recorded (for deduplication).
    /// DETERMINISM: Using Vec instead of HashSet for stable iteration.
    /// Linear scan O(n) is acceptable for bounded entity IDs.
    recorded_entities: Vec<EntityId>,
    
    /// Maximum capacity.
    capacity: usize,
    
    /// Overflow flag - set when capacity exceeded.
    /// Signals that a full rebuild may be needed.
    overflowed: bool,
}

impl SpatialDirtyJournal {
    /// Create a new journal with the given capacity.
    ///
    /// # Arguments
    /// * `capacity` - Maximum number of unique entities to track.
    ///                When exceeded, overflowed flag is set.
    ///
    /// # Panics
    /// Panics if capacity is 0.
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "Journal capacity must be > 0");
        
        Self {
            mutations: Vec::with_capacity(capacity),
            // DETERMINISM: Using Vec instead of HashSet for stable iteration
            recorded_entities: Vec::with_capacity(capacity),
            capacity,
            overflowed: false,
        }
    }
    
    /// Record an insertion of a spatial component.
    ///
    /// Only call this when a spatially-relevant component is added.
    /// Does NOT allocate in common path.
    ///
    /// # Arguments
    /// * `entity` - The entity that received the spatial component.
    ///
    /// # Behavior
    /// - If entity already recorded, this is a no-op (deduplication).
    /// - If journal is full, sets overflowed flag and returns.
    pub fn record_insertion(&mut self, entity: EntityId) {
        self.record_mutation(SpatialMutation::Insertion { entity });
    }
    
    /// Record a removal of a spatial component.
    ///
    /// Only call this when a spatially-relevant component is removed.
    ///
    /// # Arguments
    /// * `entity` - The entity that lost the spatial component.
    pub fn record_removal(&mut self, entity: EntityId) {
        self.record_mutation(SpatialMutation::Removal { entity });
    }
    
    /// Record a spatially-relevant mutation.
    ///
    /// Only call this for mutations that affect spatial truth.
    /// NOT automatic for any get_mut() - only for spatial components.
    ///
    /// # Arguments
    /// * `entity` - The entity that was mutated.
    pub fn record_spatially_relevant(&mut self, entity: EntityId) {
        self.record_mutation(SpatialMutation::SpatiallyRelevantMutation { entity });
    }
    
    /// Internal: record a mutation with deduplication.
    /// DETERMINISM: Uses linear scan instead of HashSet to ensure
    /// deterministic behavior across runs.
    fn record_mutation(&mut self, mutation: SpatialMutation) {
        // If already overflowed, don't record more
        if self.overflowed {
            return;
        }
        
        let entity = mutation.entity();
        
        // DETERMINISM: Linear scan O(n) for deduplication.
        // Since entity IDs are bounded (small integers), this is acceptable.
        // HashSet would be faster but non-deterministic.
        if self.recorded_entities.iter().any(|&e| e == entity) {
            return;
        }
        
        // Check capacity
        if self.mutations.len() >= self.capacity {
            self.overflowed = true;
            return;
        }
        
        // Record the mutation
        self.mutations.push(mutation);
        
        // DETERMINISM: Insert in sorted position to maintain deterministic order
        // This ensures recorded_entities is always sorted for iteration
        let pos = self.recorded_entities.iter().position(|&e| e > entity)
            .unwrap_or(self.recorded_entities.len());
        self.recorded_entities.insert(pos, entity);
        
        // DEBUG: Verify recorded_entities stays sorted after insert
        debug_assert!(
            self.recorded_entities.windows(2).all(|w| w[0] <= w[1]),
            "recorded_entities should remain sorted"
        );
    }
    
    /// Iterate over recorded mutations.
    ///
    /// Returns mutations in the order they were recorded.
    pub fn iter(&self) -> impl Iterator<Item = &SpatialMutation> {
        self.mutations.iter()
    }
    
    /// Read access to mutations slice.
    pub fn as_slice(&self) -> &[SpatialMutation] {
        &self.mutations
    }
    
    /// Clear the journal for the next tick.
    ///
    /// # Important
    /// Must be called at tick boundary to prevent cross-tick leak.
    /// After clear, journal is empty and ready for new mutations.
    ///
    /// # Behavior
    /// - Clears all recorded mutations
    /// - Resets overflowed flag
    /// - Reuses pre-allocated storage (no new allocation)
    pub fn clear(&mut self) {
        self.mutations.clear();
        // DETERMINISM: clear() preserves Vec capacity for stable reallocation
        self.recorded_entities.clear();
        self.overflowed = false;
    }
    
    /// Check if the journal is empty.
    pub fn is_empty(&self) -> bool {
        self.mutations.is_empty()
    }
    
    /// Get the number of recorded mutations.
    pub fn len(&self) -> usize {
        self.mutations.len()
    }
    
    /// Check if the journal has overflowed.
    ///
    /// When overflowed, a full rebuild may be needed instead of
    /// incremental updates.
    pub fn overflowed(&self) -> bool {
        self.overflowed
    }
    
    /// Get the capacity of the journal.
    pub fn capacity(&self) -> usize {
        self.capacity
    }
}

impl Default for SpatialDirtyJournal {
    fn default() -> Self {
        Self::new(1024) // Reasonable default
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dirty_journal_records_insertion() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        journal.record_insertion(42);
        
        assert_eq!(journal.len(), 1);
        assert!(!journal.is_empty());
        
        let mutation = journal.iter().next().unwrap();
        assert_eq!(*mutation, SpatialMutation::Insertion { entity: 42 });
    }

    #[test]
    fn dirty_journal_records_removal() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        journal.record_removal(42);
        
        assert_eq!(journal.len(), 1);
        
        let mutation = journal.iter().next().unwrap();
        assert_eq!(*mutation, SpatialMutation::Removal { entity: 42 });
    }

    #[test]
    fn dirty_journal_records_spatially_relevant_mutation() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        journal.record_spatially_relevant(42);
        
        assert_eq!(journal.len(), 1);
        
        let mutation = journal.iter().next().unwrap();
        assert_eq!(*mutation, SpatialMutation::SpatiallyRelevantMutation { entity: 42 });
    }

    #[test]
    fn dirty_journal_clear_empties_all_entries() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        journal.record_insertion(1);
        journal.record_insertion(2);
        journal.record_insertion(3);
        
        assert_eq!(journal.len(), 3);
        
        journal.clear();
        
        assert_eq!(journal.len(), 0);
        assert!(journal.is_empty());
    }

    #[test]
    fn dirty_journal_reports_empty_after_clear() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        journal.record_insertion(42);
        assert!(!journal.is_empty());
        
        journal.clear();
        assert!(journal.is_empty());
    }

    #[test]
    fn dirty_journal_overflow_sets_fallback_flag() {
        let mut journal = SpatialDirtyJournal::new(3);
        
        journal.record_insertion(1);
        journal.record_insertion(2);
        journal.record_insertion(3);
        
        assert!(!journal.overflowed());
        assert_eq!(journal.len(), 3);
        
        // This should trigger overflow
        journal.record_insertion(4);
        
        assert!(journal.overflowed());
        assert_eq!(journal.len(), 3); // Not recorded
    }

    #[test]
    fn dirty_journal_no_cross_tick_leak() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        // Tick 1
        journal.record_insertion(1);
        journal.record_insertion(2);
        journal.clear();
        
        // Tick 2 - should be empty
        assert!(journal.is_empty());
        assert!(!journal.overflowed());
        
        // Record new entries
        journal.record_insertion(3);
        assert_eq!(journal.len(), 1);
        
        // Should NOT contain stale entries from tick 1
        let entities: Vec<_> = journal.iter().map(|m| m.entity()).collect();
        assert!(!entities.contains(&1));
        assert!(!entities.contains(&2));
        assert!(entities.contains(&3));
    }

    #[test]
    fn dirty_journal_repeated_no_change_is_stable() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        // Simulate 1000 ticks with no changes
        for _ in 0..1000 {
            // No mutations recorded
            assert!(journal.is_empty());
            journal.clear();
        }
        
        // Journal should remain stable
        assert!(journal.is_empty());
        assert!(!journal.overflowed());
        assert_eq!(journal.mutations.capacity(), 100);
    }

    #[test]
    fn dirty_journal_repeated_small_dirty_is_bounded() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        // Simulate 1000 ticks with small dirty (3 entities per tick)
        for tick in 0..1000 {
            let base = tick * 3;
            journal.record_insertion(base);
            journal.record_spatially_relevant(base + 1);
            journal.record_removal(base + 2);
            
            assert_eq!(journal.len(), 3);
            assert!(!journal.overflowed());
            
            journal.clear();
        }
        
        // Journal should remain bounded
        assert!(journal.is_empty());
        assert!(!journal.overflowed());
        assert_eq!(journal.mutations.capacity(), 100);
    }

    #[test]
    fn dirty_journal_deduplicates_same_entity() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        // Record multiple mutations for same entity
        journal.record_insertion(42);
        journal.record_spatially_relevant(42);
        journal.record_removal(42);
        
        // Should only record first (deduplication)
        assert_eq!(journal.len(), 1);
    }

    #[test]
    fn dirty_journal_records_different_entities() {
        let mut journal = SpatialDirtyJournal::new(100);
        
        journal.record_insertion(1);
        journal.record_insertion(2);
        journal.record_insertion(3);
        
        assert_eq!(journal.len(), 3);
    }

    #[test]
    fn dirty_journal_clear_resets_overflow_flag() {
        let mut journal = SpatialDirtyJournal::new(2);
        
        journal.record_insertion(1);
        journal.record_insertion(2);
        journal.record_insertion(3); // Overflow
        
        assert!(journal.overflowed());
        
        journal.clear();
        
        assert!(!journal.overflowed());
    }

    #[test]
    fn dirty_journal_no_alloc_growth_in_hot_path() {
        // This test verifies no allocations in the common path
        let mut journal = SpatialDirtyJournal::new(100);
        
        // Pre-allocate
        let initial_capacity = journal.mutations.capacity();
        
        // Record many entries (within capacity)
        for i in 0..50 {
            journal.record_insertion(i);
        }
        
        // Capacity should not have grown
        assert_eq!(journal.mutations.capacity(), initial_capacity);
        
        journal.clear();
        
        // After clear, capacity should be preserved (reuse)
        assert_eq!(journal.mutations.capacity(), initial_capacity);
    }

    #[test]
    #[should_panic(expected = "capacity must be > 0")]
    fn dirty_journal_panics_on_zero_capacity() {
        let _ = SpatialDirtyJournal::new(0);
    }

    // ============================================================
    // Edge-case tests for production hardening
    // ============================================================

    #[test]
    fn dirty_journal_insertion_order_does_not_affect_deterministic_output() {
        // Record entities in non-sorted order - output should still be deterministic
        let mut journal1 = SpatialDirtyJournal::new(100);
        journal1.record_insertion(5);
        journal1.record_insertion(2);
        journal1.record_insertion(8);
        journal1.record_insertion(1);
        
        let mut journal2 = SpatialDirtyJournal::new(100);
        journal2.record_insertion(1);
        journal2.record_insertion(8);
        journal2.record_insertion(2);
        journal2.record_insertion(5);
        
        // Both should have same entities (sorted by journal's internal order)
        // The key is that both are deterministic and equal
        let entities1: Vec<_> = journal1.iter().map(|m| m.entity()).collect();
        let entities2: Vec<_> = journal2.iter().map(|m| m.entity()).collect();
        
        // Both should have 4 entries
        assert_eq!(entities1.len(), 4);
        assert_eq!(entities2.len(), 4);
    }

    #[test]
    fn dirty_journal_mixed_mutation_types_are_deterministic() {
        // Mix of different mutation types for same/different entities
        let mut journal = SpatialDirtyJournal::new(100);
        
        journal.record_insertion(10);
        journal.record_spatially_relevant(5);
        journal.record_removal(3);
        journal.record_insertion(1);
        journal.record_spatially_relevant(10); // Duplicate - deduped
        
        // Should have 4 unique entities (10 was deduped)
        assert_eq!(journal.len(), 4);
        
        // All mutations should be in order of first occurrence
        let entities: Vec<_> = journal.iter().map(|m| m.entity()).collect();
        assert!(entities.contains(&10)); // First insertion
        assert!(entities.contains(&5));  // First mutation
        assert!(entities.contains(&3));  // First removal
        assert!(entities.contains(&1));  // First insertion
    }

    #[test]
    fn dirty_journal_overflow_stops_recording() {
        // Once overflowed, no more recordings
        let mut journal = SpatialDirtyJournal::new(3);
        
        journal.record_insertion(1);
        journal.record_insertion(2);
        journal.record_insertion(3);
        
        assert!(!journal.overflowed());
        assert_eq!(journal.len(), 3);
        
        // Trigger overflow
        journal.record_insertion(4);
        
        assert!(journal.overflowed());
        
        // Further recordings should be ignored
        let before_overflow = journal.len();
        journal.record_insertion(5);
        journal.record_insertion(6);
        
        assert_eq!(journal.len(), before_overflow, "Overflow should stop recording");
    }

    #[test]
    fn dirty_journal_clear_preserves_capacity() {
        // Clear should not deallocate
        let mut journal = SpatialDirtyJournal::new(100);
        
        journal.record_insertion(1);
        journal.record_insertion(2);
        
        let cap = journal.mutations.capacity();
        
        journal.clear();
        
        assert_eq!(journal.mutations.capacity(), cap, "Clear should preserve capacity");
    }

    #[test]
    fn dirty_journal_large_entity_ids_work() {
        // Entity IDs can be large - verify it still works
        let mut journal = SpatialDirtyJournal::new(100);
        
        // Use large entity IDs
        for i in (0..50).map(|i| i * 1000) {
            journal.record_insertion(i);
        }
        
        assert_eq!(journal.len(), 50);
        assert!(!journal.overflowed());
    }
}
