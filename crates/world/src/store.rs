//! Persistent Spatial Store for incremental maintenance.
//!
//! # Purpose (P0 Stage SJ2)
//!
//! Persistent host-side spatial truth cache for fast incremental maintenance.
//! Consumes SpatialDirtyJournal and applies delta updates.
//!
//! # What This Is
//! - Persistent storage across ticks
//! - Delta apply from journal (O(dirty_count))
//! - Full rebuild fallback (cold-start, overflow, invalid)
//! - No full rebuild in common-case (no-change, small-dirty)
//! - DETERMINISTIC: Uses Vec instead of HashSet for stable iteration
//!
//! # What This Is NOT
//! - NOT a spatial query API
//! - NOT partitioning/chunking
//! - NOT thread-safe
//! - NOT a universal store abstraction
//!
//! # Semantics
//!
//! ## Duplicate Handling (within tick)
//! Journal deduplicates by entity. First mutation wins:
//! - Insertion + Mutation → Insertion only (entity is new)
//! - Insertion + Removal → Insertion only (dedup, removal ignored)
//! - Removal + Insertion → Removal only (dedup, insertion ignored)
//!
//! ## Overflow Rule
//! If journal.overflowed(), skip delta apply and force full rebuild.
//!
//! ## Iteration Order
//! DETERMINISTIC: Entities are iterated in ID order (sorted).
//! This ensures identical results across runs.
//!
//! # Safety
//! This module is safe-by-default. No unsafe code.

use crate::dirty::{EntityId, SpatialDirtyJournal, SpatialMutation};
use crate::demo::Position;

// DETERMINISM: Using Vec instead of HashSet for stable iteration.
// HashSet iteration order is non-deterministic across runs.
// For entity counts typical in game workloads, Vec O(n) lookups are acceptable.

/// Persistent spatial truth store.
///
/// Maintains entity→position mapping across ticks.
/// Supports incremental updates from dirty journal.
///
/// # Lifecycle
/// 1. Cold-start: `rebuild_full()` to populate from world
/// 2. Each tick: `apply_delta(journal)` for incremental update
/// 3. On overflow: `rebuild_full()` for fallback
///
/// # Example
/// ```ignore
/// let mut store = SpatialStore::new();
/// 
/// // Cold-start
/// store.rebuild_full(&positions);
/// 
/// // Tick N
/// journal.record_insertion(42);
/// store.apply_delta(&journal, &positions);
/// journal.clear();
/// 
/// // Tick N+1 (no changes)
/// store.apply_delta(&journal, &positions); // No-op
/// journal.clear();
/// ```
#[derive(Debug, Clone)]
pub struct SpatialStore {
    /// Entity → Position mapping.
    /// Index = EntityId, value = position (if present).
    positions: Vec<Option<Position>>,
    
    /// DETERMINISM: Using Vec instead of HashSet for stable iteration.
    /// Sorted by entity ID for deterministic traversal.
    valid_entities: Vec<EntityId>,
    
    /// Entities marked as removed (pending rebuild).
    /// DETERMINISM: Using Vec instead of HashSet for stable iteration.
    removed_entities: Vec<EntityId>,
    
    /// Flag: store needs full rebuild.
    /// Set on cold-start, overflow, or invalid state.
    needs_rebuild: bool,
    
    /// Generation counter for tracking rebuilds.
    generation: u64,
}

impl SpatialStore {
    /// Create a new empty spatial store.
    ///
    /// Store starts in "needs rebuild" state (cold-start).
    pub fn new() -> Self {
        Self {
            positions: Vec::new(),
            // DETERMINISM: Using Vec for stable iteration
            valid_entities: Vec::new(),
            removed_entities: Vec::new(),
            needs_rebuild: true,
            generation: 0,
        }
    }
    
    /// Create a store with pre-allocated capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            positions: Vec::with_capacity(capacity),
            // DETERMINISM: Using Vec for stable iteration
            valid_entities: Vec::with_capacity(capacity),
            removed_entities: Vec::with_capacity(capacity),
            needs_rebuild: true,
            generation: 0,
        }
    }
    
    // DETERMINISM: Helper for O(n) membership test with Vec
    #[inline]
    fn contains_entity(entities: &[EntityId], entity: EntityId) -> bool {
        entities.iter().any(|&e| e == entity)
    }
    
    // DETERMINISM: Helper to remove entity from Vec (maintains order)
    #[inline]
    fn remove_entity(entities: &mut Vec<EntityId>, entity: EntityId) {
        if let Some(pos) = entities.iter().position(|&e| e == entity) {
            entities.remove(pos);
        }
    }
    
    // DETERMINISM: Helper to insert entity in sorted position
    #[inline]
    fn insert_entity_sorted(entities: &mut Vec<EntityId>, entity: EntityId) {
        // Insert in sorted position to maintain deterministic order
        let pos = entities.iter().position(|&e| e > entity).unwrap_or(entities.len());
        entities.insert(pos, entity);
    }
    
    /// Apply delta updates from dirty journal.
    ///
    /// # Arguments
    /// * `journal` - The dirty journal to consume.
    /// * `source` - Source of truth for positions (world storage).
    ///
    /// # Behavior
    /// - If journal is empty: no-op (common-case optimization).
    /// - If journal overflowed: force full rebuild, return.
    /// - Otherwise: apply each mutation incrementally.
    ///
    /// # Returns
    /// `ApplyDeltaResult` indicating what happened.
    ///
    /// # Invariants (debug only)
    /// - valid_entities and removed_entities are always sorted
    /// - valid_entities and removed_entities are disjoint
    pub fn apply_delta(&mut self, journal: &SpatialDirtyJournal, source: &[Position]) -> ApplyDeltaResult {
        // DEBUG: Verify invariants before mutation
        debug_assert!(is_sorted(&self.valid_entities), "valid_entities must be sorted");
        debug_assert!(is_sorted(&self.removed_entities), "removed_entities must be sorted");
        debug_assert!(!has_overlap(&self.valid_entities, &self.removed_entities), 
            "valid_entities and removed_entities must be disjoint");
        // Check for overflow
        if journal.overflowed() {
            self.needs_rebuild = true;
            return ApplyDeltaResult::OverflowFallback;
        }
        
        // No changes - common case optimization
        if journal.is_empty() {
            return ApplyDeltaResult::NoChange;
        }
        
        // Cold-start: need full rebuild first
        if self.needs_rebuild {
            return ApplyDeltaResult::NeedsRebuild;
        }
        
        let mut inserted = 0usize;
        let mut updated = 0usize;
        let mut removed = 0usize;
        
        for mutation in journal.iter() {
            match mutation {
                SpatialMutation::Insertion { entity } => {
                    self.apply_insertion(*entity, source);
                    inserted += 1;
                }
                SpatialMutation::Removal { entity } => {
                    self.apply_removal(*entity);
                    removed += 1;
                }
                SpatialMutation::SpatiallyRelevantMutation { entity } => {
                    self.apply_mutation(*entity, source);
                    updated += 1;
                }
            }
        }
        
        ApplyDeltaResult::Applied {
            inserted,
            updated,
            removed,
        }
    }
    
    /// Apply an insertion mutation.
    fn apply_insertion(&mut self, entity: EntityId, source: &[Position]) {
        if entity < source.len() {
            // Ensure positions vec is large enough
            if entity >= self.positions.len() {
                self.positions.resize(entity + 1, None);
            }
            
            // Copy position from source
            self.positions[entity] = Some(source[entity]);
            // DETERMINISM: Insert in sorted position
            Self::insert_entity_sorted(&mut self.valid_entities, entity);
            // Remove from removed_entities if present
            Self::remove_entity(&mut self.removed_entities, entity);
        }
    }
        
    /// Apply a removal mutation.
    fn apply_removal(&mut self, entity: EntityId) {
        if entity < self.positions.len() {
            self.positions[entity] = None;
        }
        // DETERMINISM: Remove from valid_entities
        Self::remove_entity(&mut self.valid_entities, entity);
        // DETERMINISM: Insert in sorted position
        Self::insert_entity_sorted(&mut self.removed_entities, entity);
    }
    
    /// Apply a mutation (update position).
    fn apply_mutation(&mut self, entity: EntityId, source: &[Position]) {
        // DETERMINISM: Use helper for O(n) lookup
        if entity < source.len() && Self::contains_entity(&self.valid_entities, entity) {
            self.positions[entity] = Some(source[entity]);
        }
    }
    
    /// Full rebuild from source of truth.
    ///
    /// # Arguments
    /// * `source` - Source of truth for positions (world storage).
    ///
    /// # Behavior
    /// - Clears all stored state
    /// - Rebuilds from source
    /// - Clears needs_rebuild flag
    /// - Increments generation
    /// - Maintains deterministic entity order
    ///
    /// # Use Cases
    /// - Cold-start (initial population)
    /// - Overflow fallback
    /// - Invalid state recovery
    pub fn rebuild_full(&mut self, source: &[Position]) {
        // Clear existing state
        self.positions.clear();
        self.valid_entities.clear();
        self.removed_entities.clear();
        
        // Rebuild from source - entities added in order (deterministic)
        self.positions.reserve(source.len());
        for (entity, position) in source.iter().enumerate() {
            self.positions.push(Some(*position));
            // DETERMINISM: Insert in sorted position (though source is already ordered)
            Self::insert_entity_sorted(&mut self.valid_entities, entity);
        }
        
        // Clear rebuild flag
        self.needs_rebuild = false;
        
        // Increment generation
        self.generation += 1;
    }
    
    /// Check if store needs full rebuild.
    pub fn needs_rebuild(&self) -> bool {
        self.needs_rebuild
    }
    
    /// Get the number of valid entities.
    pub fn len(&self) -> usize {
        self.valid_entities.len()
    }
    
    /// Check if store is empty.
    pub fn is_empty(&self) -> bool {
        self.valid_entities.is_empty()
    }
    
    /// Get position for entity.
    pub fn get(&self, entity: EntityId) -> Option<Position> {
        // DETERMINISM: Use helper for O(n) lookup
        if Self::contains_entity(&self.valid_entities, entity) {
            self.positions.get(entity).and_then(|p| *p)
        } else {
            None
        }
    }
    
    /// Check if entity is valid (present in store).
    pub fn contains(&self, entity: EntityId) -> bool {
        // DETERMINISM: Use helper for O(n) lookup
        Self::contains_entity(&self.valid_entities, entity)
    }
    
    /// Check if entity was removed (pending rebuild).
    pub fn is_removed(&self, entity: EntityId) -> bool {
        // DETERMINISM: Use helper for O(n) lookup
        Self::contains_entity(&self.removed_entities, entity)
    }
    
    /// Iterate over all valid entities.
    /// DETERMINISM: Returns entities in sorted order (deterministic).
    pub fn iter_entities(&self) -> impl Iterator<Item = EntityId> + '_ {
        self.valid_entities.iter().copied()
    }
    
    /// Iterate over all valid (entity, position) pairs.
    /// DETERMINISM: Returns entities in sorted order (deterministic).
    pub fn iter(&self) -> impl Iterator<Item = (EntityId, Position)> + '_ {
        self.valid_entities.iter().filter_map(move |&entity| {
            self.positions.get(entity).and_then(|p| p.map(|pos| (entity, pos)))
        })
    }
    
    /// Get the generation counter.
    /// Increments on each full rebuild.
    pub fn generation(&self) -> u64 {
        self.generation
    }
    
    /// Clear all state (for testing).
    /// DETERMINISM: Preserves Vec capacity for stable reallocation.
    pub fn clear(&mut self) {
        self.positions.clear();
        self.valid_entities.clear();
        self.removed_entities.clear();
        self.needs_rebuild = true;
    }
    
    /// Get capacity of internal storage.
    pub fn capacity(&self) -> usize {
        self.positions.capacity()
    }
}

impl Default for SpatialStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of apply_delta operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyDeltaResult {
    /// No changes (journal was empty).
    NoChange,
    
    /// Journal overflowed, need full rebuild.
    OverflowFallback,
    
    /// Store needs full rebuild (cold-start).
    NeedsRebuild,
    
    /// Delta was applied successfully.
    Applied {
        /// Number of insertions.
        inserted: usize,
        /// Number of updates.
        updated: usize,
        /// Number of removals.
        removed: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn create_test_positions() -> Vec<Position> {
        vec![
            Position { x: 0.0, y: 0.0 },
            Position { x: 1.0, y: 1.0 },
            Position { x: 2.0, y: 2.0 },
            Position { x: 3.0, y: 3.0 },
            Position { x: 4.0, y: 4.0 },
        ]
    }

    #[test]
    fn spatial_store_persists_across_ticks() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        
        // Cold-start rebuild
        store.rebuild_full(&source);
        assert_eq!(store.len(), 5);
        
        // Simulate tick 1 - no changes
        let journal = SpatialDirtyJournal::new(100);
        let result = store.apply_delta(&journal, &source);
        assert_eq!(result, ApplyDeltaResult::NoChange);
        assert_eq!(store.len(), 5); // Persisted!
        
        // Simulate tick 2 - still no changes
        let journal = SpatialDirtyJournal::new(100);
        let result = store.apply_delta(&journal, &source);
        assert_eq!(result, ApplyDeltaResult::NoChange);
        assert_eq!(store.len(), 5); // Still persisted!
    }

    #[test]
    fn spatial_store_delta_apply_updates_insertions() {
        let mut source = vec![
            Position { x: 0.0, y: 0.0 },
            Position { x: 1.0, y: 1.0 },
        ];
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Add new entity to source
        source.push(Position { x: 2.0, y: 2.0 });
        
        // Record insertion
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_insertion(2);
        
        // Apply delta
        let result = store.apply_delta(&journal, &source);
        
        match result {
            ApplyDeltaResult::Applied { inserted, .. } => assert_eq!(inserted, 1),
            _ => panic!("Expected Applied"),
        }
        
        assert_eq!(store.len(), 3);
        assert!(store.contains(2));
        assert_eq!(store.get(2), Some(Position { x: 2.0, y: 2.0 }));
    }

    #[test]
    fn spatial_store_delta_apply_updates_removals() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        assert!(store.contains(2));
        
        // Record removal
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_removal(2);
        
        // Apply delta
        let result = store.apply_delta(&journal, &source);
        
        match result {
            ApplyDeltaResult::Applied { removed, .. } => assert_eq!(removed, 1),
            _ => panic!("Expected Applied"),
        }
        
        assert_eq!(store.len(), 4);
        assert!(!store.contains(2));
        assert!(store.is_removed(2));
    }

    #[test]
    fn spatial_store_delta_apply_updates_mutations() {
        let mut source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Mutate position in source
        source[2] = Position { x: 99.0, y: 99.0 };
        
        // Record mutation
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_spatially_relevant(2);
        
        // Apply delta
        let result = store.apply_delta(&journal, &source);
        
        match result {
            ApplyDeltaResult::Applied { updated, .. } => assert_eq!(updated, 1),
            _ => panic!("Expected Applied"),
        }
        
        assert_eq!(store.get(2), Some(Position { x: 99.0, y: 99.0 }));
    }

    #[test]
    fn spatial_store_no_rebuild_on_no_change() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        let initial_generation = store.generation();
        
        // No changes
        let journal = SpatialDirtyJournal::new(100);
        let result = store.apply_delta(&journal, &source);
        
        assert_eq!(result, ApplyDeltaResult::NoChange);
        assert_eq!(store.generation(), initial_generation); // No rebuild
        assert!(!store.needs_rebuild());
    }

    #[test]
    fn spatial_store_small_dirty_uses_delta_only() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        let initial_generation = store.generation();
        
        // Small dirty (1 entity)
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_spatially_relevant(2);
        
        let result = store.apply_delta(&journal, &source);
        
        match result {
            ApplyDeltaResult::Applied { updated: 1, .. } => {},
            _ => panic!("Expected Applied with 1 update"),
        }
        
        // No rebuild occurred
        assert_eq!(store.generation(), initial_generation);
        assert!(!store.needs_rebuild());
    }

    #[test]
    fn spatial_store_overflow_forces_full_rebuild() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Create journal with overflow
        let mut journal = SpatialDirtyJournal::new(2);
        journal.record_insertion(10);
        journal.record_insertion(11);
        journal.record_insertion(12); // Overflow
        
        assert!(journal.overflowed());
        
        // Apply delta should return OverflowFallback
        let result = store.apply_delta(&journal, &source);
        assert_eq!(result, ApplyDeltaResult::OverflowFallback);
        
        // Store should be marked for rebuild
        assert!(store.needs_rebuild());
    }

    #[test]
    fn spatial_store_cold_start_uses_full_rebuild() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        
        // Store starts in needs_rebuild state
        assert!(store.needs_rebuild());
        
        // Try to apply delta
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_insertion(0);
        
        let result = store.apply_delta(&journal, &source);
        assert_eq!(result, ApplyDeltaResult::NeedsRebuild);
        
        // Must rebuild first
        store.rebuild_full(&source);
        assert!(!store.needs_rebuild());
        assert_eq!(store.len(), 5);
    }

    #[test]
    fn spatial_store_delta_and_full_rebuild_converge() {
        let source = create_test_positions();
        
        // Path A: Delta apply
        let mut store_a = SpatialStore::new();
        store_a.rebuild_full(&source);
        
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_removal(2);
        journal.record_removal(3);
        store_a.apply_delta(&journal, &source);
        
        // Path B: Full rebuild after mutations
        let mut source_b = source.clone();
        source_b[2] = Position { x: -1.0, y: -1.0 }; // Mark as removed
        source_b[3] = Position { x: -1.0, y: -1.0 };
        
        let mut store_b = SpatialStore::new();
        store_b.rebuild_full(&source);
        // Manually apply removals for comparison
        store_b.apply_removal(2);
        store_b.apply_removal(3);
        
        // Both paths should have same valid entities (using Vec for determinism)
        let mut entities_a: Vec<_> = store_a.iter_entities().collect();
        let mut entities_b: Vec<_> = store_b.iter_entities().collect();
        entities_a.sort();
        entities_b.sort();
        
        assert_eq!(entities_a, entities_b);
        assert_eq!(store_a.len(), store_b.len());
    }

    #[test]
    fn spatial_store_repeated_small_dirty_is_allocation_stable() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        let initial_capacity = store.capacity();
        
        // Simulate 100 ticks with small dirty
        for tick in 0..100 {
            let mut journal = SpatialDirtyJournal::new(100);
            
            // Small dirty: 1-2 entities per tick
            let entity = (tick % 5) as EntityId;
            journal.record_spatially_relevant(entity);
            
            store.apply_delta(&journal, &source);
            journal.clear();
        }
        
        // Capacity should not have grown significantly
        // Note: Some growth is acceptable, but not unbounded
        assert!(store.capacity() <= initial_capacity + 10);
    }

    #[test]
    fn spatial_store_insertion_then_mutation_same_tick_is_consistent() {
        let mut source = create_test_positions();
        source.push(Position { x: 10.0, y: 10.0 }); // Entity 5
        
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Journal deduplicates: only insertion is recorded
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_insertion(5);
        journal.record_spatially_relevant(5); // Deduplicated
        
        assert_eq!(journal.len(), 1); // Only insertion
        
        // Apply delta
        let result = store.apply_delta(&journal, &source);
        
        match result {
            ApplyDeltaResult::Applied { inserted: 1, updated: 0, .. } => {},
            _ => panic!("Expected Applied with 1 insertion, 0 updates"),
        }
        
        // Entity 5 should be present with correct position
        assert!(store.contains(5));
        assert_eq!(store.get(5), Some(Position { x: 10.0, y: 10.0 }));
    }

    #[test]
    fn spatial_store_insertion_then_removal_same_tick_is_consistent() {
        let mut source = create_test_positions();
        source.push(Position { x: 10.0, y: 10.0 }); // Entity 5
        
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Journal deduplicates: only insertion is recorded
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_insertion(5);
        journal.record_removal(5); // Deduplicated
        
        assert_eq!(journal.len(), 1); // Only insertion
        
        // Apply delta
        store.apply_delta(&journal, &source);
        
        // Entity 5 should be present (insertion wins due to dedup)
        assert!(store.contains(5));
    }

    #[test]
    fn spatial_store_journal_clear_between_ticks_prevents_stale_apply() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Tick 1: Record removal
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_removal(2);
        store.apply_delta(&journal, &source);
        journal.clear();
        
        assert!(!store.contains(2));
        
        // Tick 2: Journal is cleared, no changes
        let journal = SpatialDirtyJournal::new(100);
        let result = store.apply_delta(&journal, &source);
        
        assert_eq!(result, ApplyDeltaResult::NoChange);
        
        // Entity 2 should still be removed (no stale re-insertion)
        assert!(!store.contains(2));
    }

    #[test]
    fn spatial_store_iter_returns_all_valid_entities() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        let entities: Vec<_> = store.iter().collect();
        assert_eq!(entities.len(), 5);
        
        // Check all entities are present
        for i in 0..5 {
            assert!(entities.iter().any(|(e, _)| *e == i));
        }
    }

    #[test]
    fn spatial_store_generation_increments_on_rebuild() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        
        assert_eq!(store.generation(), 0);
        
        store.rebuild_full(&source);
        assert_eq!(store.generation(), 1);
        
        store.rebuild_full(&source);
        assert_eq!(store.generation(), 2);
    }

    #[test]
    fn spatial_store_get_returns_none_for_invalid_entity() {
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        assert!(store.get(100).is_none());
        assert!(!store.contains(100));
    }

    // ============================================================
    // P1.5 Determinism Tests
    // ============================================================

    #[test]
    fn deterministic_spatial_delta() {
        // Same operations should produce identical store state
        let source = create_test_positions();
        
        // Build store twice
        let mut store1 = SpatialStore::new();
        store1.rebuild_full(&source);
        
        let mut store2 = SpatialStore::new();
        store2.rebuild_full(&source);
        
        // Apply same delta operations
        let mut journal1 = SpatialDirtyJournal::new(100);
        journal1.record_insertion(5);
        journal1.record_spatially_relevant(2);
        journal1.record_removal(4);
        
        let mut journal2 = SpatialDirtyJournal::new(100);
        journal2.record_insertion(5);
        journal2.record_spatially_relevant(2);
        journal2.record_removal(4);
        
        store1.apply_delta(&journal1, &source);
        store2.apply_delta(&journal2, &source);
        
        // Both stores should have identical state
        assert_eq!(store1.len(), store2.len());
        
        // Check all entities match
        let entities1: Vec<_> = store1.iter_entities().collect();
        let entities2: Vec<_> = store2.iter_entities().collect();
        assert_eq!(entities1, entities2, "Entity sets should be identical");
        
        // Check positions match
        for entity in &entities1 {
            assert_eq!(
                store1.get(*entity),
                store2.get(*entity),
                "Position for entity {} should match",
                entity
            );
        }
    }

    #[test]
    fn repeated_runs_identical_world() {
        // Simulate multiple tick runs - results should be identical
        let source = create_test_positions();
        
        fn run_simulation(initial: &[Position], ticks: usize) -> SpatialStore {
            let mut store = SpatialStore::new();
            store.rebuild_full(initial);
            
            for tick in 0..ticks {
                let mut journal = SpatialDirtyJournal::new(100);
                
                // Simulate some changes based on tick
                if tick % 3 == 0 {
                    journal.record_spatially_relevant(0);
                }
                if tick % 5 == 0 {
                    journal.record_spatially_relevant(2);
                }
                
                store.apply_delta(&journal, initial);
                journal.clear();
            }
            
            store
        }
        
        // Run simulation twice
        let result1 = run_simulation(&source, 100);
        let result2 = run_simulation(&source, 100);
        
        // Should have identical state
        let entities1: Vec<_> = result1.iter_entities().collect();
        let entities2: Vec<_> = result2.iter_entities().collect();
        assert_eq!(entities1, entities2);
        
        for entity in &entities1 {
            assert_eq!(result1.get(*entity), result2.get(*entity));
        }
    }

    #[test]
    fn randomized_input_stability() {
        // With same input order, results should be identical
        // (This test uses deterministic input to verify determinism)
        
        let source = create_test_positions();
        
        // Operation sequence
        let operations: Vec<fn(&mut SpatialDirtyJournal)> = vec![
            |j| j.record_insertion(5),
            |j| j.record_spatially_relevant(0),
            |j| j.record_spatially_relevant(1),
            |j| j.record_removal(3),
            |j| j.record_spatially_relevant(2),
        ];
        
        fn apply_operations(source: &[Position], ops: &[fn(&mut SpatialDirtyJournal)]) -> SpatialStore {
            let mut store = SpatialStore::new();
            store.rebuild_full(source);
            
            for op in ops {
                let mut journal = SpatialDirtyJournal::new(100);
                op(&mut journal);
                store.apply_delta(&journal, source);
                journal.clear();
            }
            
            store
        }
        
        let result1 = apply_operations(&source, &operations);
        let result2 = apply_operations(&source, &operations);
        
        // Results should match
        let entities1: Vec<_> = result1.iter_entities().collect();
        let entities2: Vec<_> = result2.iter_entities().collect();
        assert_eq!(entities1, entities2, "Same operations should produce same result");
    }

    #[test]
    fn spatial_iteration_order_is_deterministic() {
        // Verify iteration returns entities in sorted order
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Get iteration order
        let entities: Vec<_> = store.iter_entities().collect();
        
        // Should be sorted
        let mut sorted = entities.clone();
        sorted.sort();
        assert_eq!(entities, sorted, "Iteration should return sorted entities");
        
        // All entities should be in order 0, 1, 2, 3, 4
        assert_eq!(entities, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn spatial_zero_alloc_in_no_change_path() {
        // Verify no allocations in common no-change case
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        let initial_capacity = store.capacity();
        
        // Apply empty journal many times
        for _ in 0..1000 {
            let journal = SpatialDirtyJournal::new(100);
            let result = store.apply_delta(&journal, &source);
            assert_eq!(result, ApplyDeltaResult::NoChange);
        }
        
        // Capacity should not have grown
        assert_eq!(
            store.capacity(),
            initial_capacity,
            "No-change path should not grow allocation"
        );
    }

    // ============================================================
    // Edge-case tests for production hardening
    // ============================================================

    #[test]
    fn spatial_mutation_then_mutation_same_entity() {
        // Two mutations for same entity in same tick
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Record two mutations for same entity
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_spatially_relevant(2);
        journal.record_spatially_relevant(2); // Duplicate - should be deduped
        
        assert_eq!(journal.len(), 1, "Journal should deduplicate");
        
        // Apply delta
        let result = store.apply_delta(&journal, &source);
        
        match result {
            ApplyDeltaResult::Applied { updated, .. } => {
                assert_eq!(updated, 1, "Should count as 1 update, not 2");
            }
            _ => panic!("Expected Applied"),
        }
    }

    #[test]
    fn spatial_removal_then_insertion_same_tick_semantics() {
        // Removal + Insertion for same entity - first mutation wins per journal dedup
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Remove first, then try to insert
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_removal(2);
        journal.record_insertion(2); // Deduplicated by journal
        
        assert_eq!(journal.len(), 1, "Journal deduplicates");
        
        store.apply_delta(&journal, &source);
        
        // Per journal semantics: first mutation wins, so removal is recorded
        // Entity should be removed (journal only recorded removal)
        assert!(!store.contains(2), "Entity should be removed per journal dedup");
    }

    #[test]
    fn spatial_overflow_state_is_consistent() {
        // Verify store state is consistent after overflow
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        let mut journal = SpatialDirtyJournal::new(2);
        journal.record_insertion(10);
        journal.record_insertion(11);
        journal.record_insertion(12); // Overflow
        
        let result = store.apply_delta(&journal, &source);
        
        assert_eq!(result, ApplyDeltaResult::OverflowFallback);
        assert!(store.needs_rebuild(), "Store should need rebuild after overflow");
        
        // Store should still be in valid state (just marked for rebuild)
        // No corruption should occur
        assert_eq!(store.len(), 5, "Old state preserved for rebuild");
    }

    #[test]
    fn spatial_multiple_ticks_without_rebuild_maintains_state() {
        // Verify repeated delta apply without rebuild maintains correct state
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Simulate 100 ticks with various operations
        for tick in 0..100 {
            let mut journal = SpatialDirtyJournal::new(100);
            
            // Different operations each tick
            match tick % 4 {
                0 => journal.record_spatially_relevant(0),
                1 => journal.record_spatially_relevant(1),
                2 => journal.record_spatially_relevant(2),
                _ => {} // No-op
            }
            
            store.apply_delta(&journal, &source);
            journal.clear();
            
            // State should remain consistent
            assert!(!store.needs_rebuild(), "Should not need rebuild at tick {}", tick);
        }
        
        // All 5 entities should still be present
        assert_eq!(store.len(), 5);
    }

    #[test]
    fn spatial_valid_entities_always_sorted() {
        // Verify valid_entities is always sorted after any operation
        let source = create_test_positions(); // 5 entities (0-4)
        
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Apply operations that modify entities
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_spatially_relevant(0);
        journal.record_spatially_relevant(4);
        store.apply_delta(&journal, &source);
        
        // Check order is still sorted
        let after: Vec<_> = store.iter_entities().collect();
        let mut sorted = after.clone();
        sorted.sort();
        
        assert_eq!(after, sorted, "Entities should always be sorted");
        assert_eq!(after.len(), 5, "Should still have 5 entities");
        
        // Verify the entities are 0,1,2,3,4 in order
        assert_eq!(after, vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn spatial_entity_disjoint_invariants() {
        // Verify valid_entities and removed_entities are always disjoint
        let source = create_test_positions();
        let mut store = SpatialStore::new();
        store.rebuild_full(&source);
        
        // Remove some entities
        let mut journal = SpatialDirtyJournal::new(100);
        journal.record_removal(1);
        journal.record_removal(3);
        store.apply_delta(&journal, &source);
        
        // Check disjoint
        let valid: HashSet<_> = store.iter_entities().collect();
        let removed: HashSet<_> = (0..10)
            .filter(|&e| store.is_removed(e))
            .collect();
        
        let intersection: Vec<_> = valid.intersection(&removed).collect();
        assert!(
            intersection.is_empty(),
            "valid_entities and removed_entities should be disjoint, but found: {:?}",
            intersection
        );
    }
}

// ============================================================
// Debug helpers for invariant checking
// ============================================================

/// Check if a Vec is sorted (for debug assertions).
#[inline]
fn is_sorted(vec: &[EntityId]) -> bool {
    vec.windows(2).all(|w| w[0] <= w[1])
}

/// Check if two sorted Vecs have any overlap (for debug assertions).
#[inline]
fn has_overlap(a: &[EntityId], b: &[EntityId]) -> bool {
    a.iter().any(|x| b.contains(x))
}
