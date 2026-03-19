//! Toy world for minimal view builder prototype.
//!
//! This is NOT a full ECS implementation.
//! It's a minimal mock for proving the narrow access model.

use std::any::{Any, TypeId};
use std::cell::{Ref, RefCell, RefMut};
use std::collections::HashMap;

/// Error types for toy world operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldError {
    /// The requested storage does not exist.
    MissingStorage(String),
    
    /// The storage is already borrowed mutably.
    AlreadyBorrowedMutably(String),
    
    /// The storage is already borrowed immutably.
    AlreadyBorrowedImmutably(String),
}

impl std::fmt::Display for WorldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorldError::MissingStorage(name) => {
                write!(f, "Storage '{}' does not exist in world", name)
            }
            WorldError::AlreadyBorrowedMutably(name) => {
                write!(f, "Storage '{}' is already borrowed mutably", name)
            }
            WorldError::AlreadyBorrowedImmutably(name) => {
                write!(f, "Storage '{}' is already borrowed immutably", name)
            }
        }
    }
}

impl std::error::Error for WorldError {}

/// A component storage.
///
/// For B1 prototype, this is just a RefCell<Any>.
/// No sparse sets, no archetypes, no generations.
type Storage = RefCell<Box<dyn Any>>;

/// Minimal toy world for view builder prototype.
///
/// # Purpose
/// Prove that descriptor-driven narrow access works.
///
/// # What This Is NOT
/// - NOT a full ECS
/// - NOT production-ready
/// - NOT optimized
/// - NOT for real engine integration
pub struct ToyWorld {
    /// Component storages by type.
    storages: HashMap<TypeId, Storage>,
    
    /// Storage names for error messages.
    storage_names: HashMap<TypeId, &'static str>,
}

impl ToyWorld {
    /// Create a new empty toy world.
    pub fn new() -> Self {
        Self {
            storages: HashMap::new(),
            storage_names: HashMap::new(),
        }
    }
    
    /// Register a component storage.
    ///
    /// For B1, we just store an empty Vec<T>.
    pub fn register_component<T: 'static>(&mut self) {
        let type_id = TypeId::of::<T>();
        let storage = RefCell::new(Box::new(Vec::<T>::new()));
        self.storages.insert(type_id, storage);
        self.storage_names.insert(type_id, std::any::type_name::<T>());
    }
    
    /// Check if a component storage exists.
    pub fn has_component<T: 'static>(&self) -> bool {
        self.storages.contains_key(&TypeId::of::<T>())
    }
    
    /// Check if a component storage exists by TypeId.
    pub fn has_component_by_id(&self, type_id: TypeId) -> bool {
        self.storages.contains_key(&type_id)
    }
    
    /// Get the name of a component storage.
    pub fn component_name<T: 'static>(&self) -> Option<&'static str> {
        self.storage_names.get(&TypeId::of::<T>()).copied()
    }
    
    /// Get the name of a component storage by TypeId.
    pub fn component_name_by_id(&self, type_id: TypeId) -> Option<&'static str> {
        self.storage_names.get(&type_id).copied()
    }
    
    /// Get immutable access to a component storage.
    ///
    /// # Errors
    /// Returns error if:
    /// - Storage doesn't exist
    /// - Storage is already borrowed mutably
    pub fn get_storage<T: 'static>(&self) -> Result<Ref<Vec<T>>, WorldError> {
        let type_id = TypeId::of::<T>();
        
        let storage = self.storages.get(&type_id).ok_or_else(|| {
            let name = self.storage_names.get(&type_id)
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("{:?}", type_id));
            WorldError::MissingStorage(name)
        })?;
        
        let ref_cell = storage.try_borrow().map_err(|_| {
            let name = self.storage_names.get(&type_id).unwrap();
            WorldError::AlreadyBorrowedMutably(name.to_string())
        })?;
        
        // This is safe because we know the storage contains Vec<T>
        Ok(Ref::map(ref_cell, |any| {
            any.downcast_ref::<Vec<T>>().expect("Storage type mismatch")
        }))
    }
    
    /// Get mutable access to a component storage.
    ///
    /// # Errors
    /// Returns error if:
    /// - Storage doesn't exist
    /// - Storage is already borrowed (mutably or immutably)
    pub fn get_storage_mut<T: 'static>(&self) -> Result<RefMut<Vec<T>>, WorldError> {
        let type_id = TypeId::of::<T>();
        
        let storage = self.storages.get(&type_id).ok_or_else(|| {
            let name = self.storage_names.get(&type_id)
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("{:?}", type_id));
            WorldError::MissingStorage(name)
        })?;
        
        let ref_cell = storage.try_borrow_mut().map_err(|_| {
            let name = self.storage_names.get(&type_id).unwrap();
            WorldError::AlreadyBorrowedImmutably(name.to_string())
        })?;
        
        // This is safe because we know the storage contains Vec<T>
        Ok(RefMut::map(ref_cell, |any| {
            any.downcast_mut::<Vec<T>>().expect("Storage type mismatch")
        }))
    }
}

impl Default for ToyWorld {
    fn default() -> Self {
        Self::new()
    }
}
