//! Spatial storage with dirty journal integration.
//!
//! # Purpose (P0 Stage SJ1)
//!
//! Minimal integration between spatially-relevant storage and dirty journal.
//! Only Position component is tracked as spatially relevant.
//!
//! # What This Is
//! - WriteStorage wrapper that records spatially-relevant mutations
//! - Only for spatial components (Position)
//! - Records insertions, removals, and spatially-relevant mutations
//!
//! # What This Is NOT
//! - NOT automatic for all components
//! - NOT automatic for any get_mut()
//! - NOT a universal dirty marking system

use crate::dirty::{EntityId, SpatialDirtyJournal};
use crate::storage::WriteStorage;
use crate::demo::Position;

/// Spatially-aware storage for Position component.
///
/// Records mutations to the dirty journal.
/// This is the ONLY storage type that marks the journal.
pub struct SpatialPositionStorage<'a> {
    /// Underlying storage.
    storage: WriteStorage<'a, Position>,
    
    /// Dirty journal to record mutations.
    journal: &'a mut SpatialDirtyJournal,
}

impl<'a> SpatialPositionStorage<'a> {
    /// Create a new spatial position storage.
    ///
    /// # Arguments
    /// * `storage` - The underlying Position storage.
    /// * `journal` - The dirty journal to record mutations.
    pub fn new(storage: WriteStorage<'a, Position>, journal: &'a mut SpatialDirtyJournal) -> Self {
        Self { storage, journal }
    }
    
    /// Get a reference to a position by index.
    pub fn get(&self, index: usize) -> Option<&Position> {
        self.storage.get(index)
    }
    
    /// Get a mutable reference to a position by index.
    ///
    /// # Spatially Relevant
    /// This marks the entity as having a spatially-relevant mutation.
    /// The entity index is treated as the entity ID.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Position> {
        // Mark as spatially relevant mutation
        let entity = index as EntityId;
        self.journal.record_spatially_relevant(entity);
        
        self.storage.get_mut(index)
    }
    
    /// Add a new position component.
    ///
    /// # Insertion
    /// This records an insertion in the journal.
    /// The new entity index is based on current length.
    pub fn push(&mut self, position: Position) {
        // The entity ID is the index it will have after push
        let entity = self.storage.len() as EntityId;
        self.journal.record_insertion(entity);
        
        self.storage.push(position);
    }
    
    /// Iterate over all positions.
    pub fn iter(&self) -> impl Iterator<Item = &Position> {
        self.storage.iter()
    }
    
    /// Iterate mutably over all positions.
    ///
    /// # Warning
    /// This does NOT automatically mark entities as dirty.
    /// Use get_mut() for individual mutations that need tracking.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Position> {
        self.storage.iter_mut()
    }
    
    /// Get the number of positions.
    pub fn len(&self) -> usize {
        self.storage.len()
    }
    
    /// Check if the storage is empty.
    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
    
    /// Remove a position at the given index.
    ///
    /// # Removal
    /// This records a removal in the journal.
    pub fn remove(&mut self, index: usize) -> Option<Position> {
        if index < self.storage.len() {
            let entity = index as EntityId;
            self.journal.record_removal(entity);
            
            // For simplicity, we just mark as removed
            // In a real implementation, this would actually remove
            // and handle entity ID remapping
        }
        
        // Note: Vec::remove would shift elements, breaking entity IDs
        // For this prototype, we just mark as removed in journal
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dirty::SpatialDirtyJournal;
    use std::cell::RefCell;
    
    #[test]
    fn spatially_relevant_storage_marks_journal() {
        let positions = RefCell::new(vec![
            Position { x: 0.0, y: 0.0 },
            Position { x: 1.0, y: 1.0 },
        ]);
        let mut journal = SpatialDirtyJournal::new(100);
        
        {
            let storage = WriteStorage::new(positions.borrow_mut());
            let mut spatial = SpatialPositionStorage::new(storage, &mut journal);
            
            // This should mark entity 0 as spatially relevant mutation
            spatial.get_mut(0).unwrap().x = 5.0;
        }
        
        assert_eq!(journal.len(), 1);
        let mutation = journal.iter().next().unwrap();
        assert_eq!(*mutation, crate::dirty::SpatialMutation::SpatiallyRelevantMutation { entity: 0 });
    }

    #[test]
    fn spatially_relevant_push_marks_insertion() {
        let positions = RefCell::new(Vec::new());
        let mut journal = SpatialDirtyJournal::new(100);
        
        {
            let storage = WriteStorage::new(positions.borrow_mut());
            let mut spatial = SpatialPositionStorage::new(storage, &mut journal);
            
            spatial.push(Position { x: 0.0, y: 0.0 });
        }
        
        assert_eq!(journal.len(), 1);
        let mutation = journal.iter().next().unwrap();
        assert_eq!(*mutation, crate::dirty::SpatialMutation::Insertion { entity: 0 });
    }

    #[test]
    fn non_spatial_storage_does_not_mark_journal() {
        // This test verifies that non-spatial storage (like Velocity)
        // does NOT mark the journal.
        
        use crate::demo::Velocity;
        
        let velocities = RefCell::new(vec![
            Velocity { vx: 0.0, vy: 0.0 },
        ]);
        let journal = SpatialDirtyJournal::new(100);
        
        {
            let mut storage = WriteStorage::new(velocities.borrow_mut());
            
            // This should NOT mark journal (WriteStorage has no journal integration)
            storage.get_mut(0).unwrap().vx = 5.0;
        }
        
        // Journal should be empty (WriteStorage doesn't touch it)
        assert!(journal.is_empty());
    }

    #[test]
    fn multiple_mutations_record_multiple_entities() {
        let positions = RefCell::new(vec![
            Position { x: 0.0, y: 0.0 },
            Position { x: 1.0, y: 1.0 },
            Position { x: 2.0, y: 2.0 },
        ]);
        let mut journal = SpatialDirtyJournal::new(100);
        
        {
            let storage = WriteStorage::new(positions.borrow_mut());
            let mut spatial = SpatialPositionStorage::new(storage, &mut journal);
            
            spatial.get_mut(0).unwrap().x = 5.0;
            spatial.get_mut(1).unwrap().y = 6.0;
            spatial.get_mut(2).unwrap().x = 7.0;
        }
        
        assert_eq!(journal.len(), 3);
    }

    #[test]
    fn read_access_does_not_mark_journal() {
        let positions = RefCell::new(vec![
            Position { x: 0.0, y: 0.0 },
        ]);
        let mut journal = SpatialDirtyJournal::new(100);
        
        {
            let storage = WriteStorage::new(positions.borrow_mut());
            let spatial = SpatialPositionStorage::new(storage, &mut journal);
            
            // Read access should not mark journal
            let _ = spatial.get(0);
        }
        
        assert!(journal.is_empty());
    }
}
