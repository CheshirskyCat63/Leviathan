//! Storage access wrappers.
//!
//! Minimal wrappers for proving narrow access model.
//! No fancy ECS features, just safe access patterns.

use std::cell::{Ref, RefMut};

/// Read-only access to component storage.
///
/// Wraps a Ref to provide read-only access.
/// The wrapper ensures the borrow is limited to the view lifetime.
pub struct ReadStorage<'a, T> {
    storage: Ref<'a, Vec<T>>,
}

impl<'a, T> ReadStorage<'a, T> {
    /// Create a new read-only storage wrapper.
    pub fn new(storage: Ref<'a, Vec<T>>) -> Self {
        Self { storage }
    }
    
    /// Get a reference to a component by index.
    pub fn get(&self, index: usize) -> Option<&T> {
        self.storage.get(index)
    }
    
    /// Iterate over all components.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.storage.iter()
    }
    
    /// Get the number of components.
    pub fn len(&self) -> usize {
        self.storage.len()
    }
    
    /// Check if the storage is empty.
    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
}

/// Write access to component storage.
///
/// Wraps a RefMut to provide mutable access.
/// The wrapper ensures the borrow is limited to the view lifetime.
pub struct WriteStorage<'a, T> {
    storage: RefMut<'a, Vec<T>>,
}

impl<'a, T> WriteStorage<'a, T> {
    /// Create a new write storage wrapper.
    pub fn new(storage: RefMut<'a, Vec<T>>) -> Self {
        Self { storage }
    }
    
    /// Get a reference to a component by index.
    pub fn get(&self, index: usize) -> Option<&T> {
        self.storage.get(index)
    }
    
    /// Get a mutable reference to a component by index.
    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        self.storage.get_mut(index)
    }
    
    /// Iterate over all components.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.storage.iter()
    }
    
    /// Iterate mutably over all components.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.storage.iter_mut()
    }
    
    /// Get the number of components.
    pub fn len(&self) -> usize {
        self.storage.len()
    }
    
    /// Check if the storage is empty.
    pub fn is_empty(&self) -> bool {
        self.storage.is_empty()
    }
    
    /// Add a component.
    pub fn push(&mut self, component: T) {
        self.storage.push(component);
    }
}
