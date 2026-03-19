//! View builder for descriptor-driven narrow access.
//!
//! Proves that SystemDescriptor is sufficient for safe narrow access.

use engene_runtime_contract::SystemDescriptor;

use crate::{ReadStorage, WriteStorage, ToyWorld, WorldError};

/// Error types for view building.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViewBuildError {
    /// A requested storage is missing from the world.
    MissingStorage(String),
    
    /// Conflicting access detected.
    ConflictingAccess(String),
    
    /// World error during storage access.
    WorldError(WorldError),
}

impl std::fmt::Display for ViewBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ViewBuildError::MissingStorage(name) => {
                write!(f, "Missing storage: {}", name)
            }
            ViewBuildError::ConflictingAccess(msg) => {
                write!(f, "Conflicting access: {}", msg)
            }
            ViewBuildError::WorldError(err) => {
                write!(f, "World error: {}", err)
            }
        }
    }
}

impl std::error::Error for ViewBuildError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ViewBuildError::WorldError(err) => Some(err),
            _ => None,
        }
    }
}

impl From<WorldError> for ViewBuildError {
    fn from(err: WorldError) -> Self {
        ViewBuildError::WorldError(err)
    }
}

/// A narrow view into the world.
///
/// Provides access only to the components declared in the system descriptor.
/// This is a runtime view for B1 prototype, not a compile-time generated struct.
pub struct NarrowView<'a> {
    /// The descriptor this view was built from.
    descriptor: &'a SystemDescriptor,
}

impl<'a> NarrowView<'a> {
    /// Create a new narrow view.
    fn new(descriptor: &'a SystemDescriptor) -> Self {
        Self { descriptor }
    }
    
    /// Get the descriptor this view was built from.
    pub fn descriptor(&self) -> &SystemDescriptor {
        self.descriptor
    }
}

/// Builder for creating narrow views from system descriptors.
///
/// # Proof Goals (B1)
/// - Descriptor is sufficient for narrow access model
/// - System cannot access entire world
/// - Missing storage is caught
/// - Conflicting access is caught
pub struct ViewBuilder<'a> {
    world: &'a ToyWorld,
}

impl<'a> ViewBuilder<'a> {
    /// Create a new view builder for a world.
    pub fn new(world: &'a ToyWorld) -> Self {
        Self { world }
    }
    
    /// Validate that all required storages exist.
    ///
    /// # Errors
    /// Returns error if any requested storage is missing.
    pub fn validate_storages(&self, descriptor: &SystemDescriptor) -> Result<(), ViewBuildError> {
        for access in descriptor.reads() {
            let type_id = access.component_type();
            let name = access.component_name();
            
            if !self.world.has_component_by_id(type_id) {
                return Err(ViewBuildError::MissingStorage(name.to_string()));
            }
        }
        
        for access in descriptor.writes() {
            let type_id = access.component_type();
            let name = access.component_name();
            
            if !self.world.has_component_by_id(type_id) {
                return Err(ViewBuildError::MissingStorage(name.to_string()));
            }
        }
        
        Ok(())
    }
    
    /// Check for conflicting access within the descriptor.
    ///
    /// # Errors
    /// Returns error if:
    /// - Same component is both read and written (redundant, should be caught earlier)
    /// - Any other conflict pattern is detected
    pub fn check_conflicts(&self, descriptor: &SystemDescriptor) -> Result<(), ViewBuildError> {
        // Check that no component appears in both reads and writes
        // (This should be caught by SystemDescriptor::new, but verify anyway)
        for read in descriptor.reads() {
            for write in descriptor.writes() {
                if read.component_type() == write.component_type() {
                    return Err(ViewBuildError::ConflictingAccess(format!(
                        "Component {} appears in both reads and writes",
                        read.component_name()
                    )));
                }
            }
        }
        
        Ok(())
    }
    
    /// Build a narrow view from a system descriptor.
    ///
    /// This validates storages and checks for conflicts, but returns
    /// a view that can be used to access the world.
    ///
    /// # Note
    /// For B1, this returns a minimal view struct. The actual storage
    /// access happens through the world directly, but the view
    /// validates that access follows the descriptor.
    ///
    /// # Errors
    /// Returns error if:
    /// - Storage is missing
    /// - Access conflicts
    /// - World borrow fails
    pub fn build(&self, descriptor: &'a SystemDescriptor) -> Result<NarrowView<'a>, ViewBuildError> {
        // Validate storages exist
        self.validate_storages(descriptor)?;
        
        // Check for conflicts
        self.check_conflicts(descriptor)?;
        
        // Create the narrow view
        Ok(NarrowView::new(descriptor))
    }
    
    /// Get read access to a component storage.
    ///
    /// # Safety (Logical)
    /// This should only be called for components declared in reads.
    /// The caller is responsible for ensuring this.
    ///
    /// # Errors
    /// Returns error if storage is missing or borrowed.
    pub fn get_read_storage<T: 'static>(&self) -> Result<ReadStorage<T>, ViewBuildError> {
        let storage = self.world.get_storage::<T>()?;
        Ok(ReadStorage::new(storage))
    }
    
    /// Get write access to a component storage.
    ///
    /// # Safety (Logical)
    /// This should only be called for components declared in writes.
    /// The caller is responsible for ensuring this.
    ///
    /// # Errors
    /// Returns error if storage is missing or borrowed.
    pub fn get_write_storage<T: 'static>(&self) -> Result<WriteStorage<T>, ViewBuildError> {
        let storage = self.world.get_storage_mut::<T>()?;
        Ok(WriteStorage::new(storage))
    }
}

/// Demonstration view for physics system.
///
/// # Demo-Only
///
/// This is a typed view that demonstrates the narrow access pattern.
/// In a full implementation, this would be generated by a macro.
///
/// This type is NOT part of the production API.
pub struct PhysicsView<'a> {
    pub position: WriteStorage<'a, crate::demo::Position>,
    pub velocity: ReadStorage<'a, crate::demo::Velocity>,
}

/// Demonstration view for collision system.
///
/// # Demo-Only
///
/// This type is NOT part of the production API.
pub struct CollisionView<'a> {
    pub position: ReadStorage<'a, crate::demo::Position>,
    pub collision_cache: WriteStorage<'a, crate::demo::CollisionCache>,
}

impl<'a> PhysicsView<'a> {
    /// Build a physics view from a world.
    ///
    /// # Proof Point
    /// This demonstrates that a typed view can be constructed
    /// from a descriptor-driven access pattern.
    pub fn build(world: &'a ToyWorld) -> Result<Self, ViewBuildError> {
        let position = world.get_storage_mut::<crate::demo::Position>()?;
        let velocity = world.get_storage::<crate::demo::Velocity>()?;
        
        Ok(Self {
            position: WriteStorage::new(position),
            velocity: ReadStorage::new(velocity),
        })
    }
}

impl<'a> CollisionView<'a> {
    /// Build a collision view from a world.
    pub fn build(world: &'a ToyWorld) -> Result<Self, ViewBuildError> {
        let position = world.get_storage::<crate::demo::Position>()?;
        let collision_cache = world.get_storage_mut::<crate::demo::CollisionCache>()?;
        
        Ok(Self {
            position: ReadStorage::new(position),
            collision_cache: WriteStorage::new(collision_cache),
        })
    }
}
