//! Leviathan Engine Binding
//!
//! Engine abstraction trait.

use std::fmt;

/// Entity identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId(pub u64);

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Entity({})", self.0)
    }
}

/// Entity reference
#[derive(Debug, Clone)]
pub struct EntityRef {
    pub id: EntityId,
    // TODO: Add entity data
}

/// Component trait
pub trait Component: Send + Sync + 'static {}

/// Engine capabilities
bitflags::bitflags! {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct EngineCapabilities: u32 {
        const ENTITIES = 0b0001;
        const COMPONENTS = 0b0010;
        const SYSTEMS = 0b0100;
        const PHYSICS = 0b1000;
        const RENDERING = 0b0001_0000;
        const AUDIO = 0b0010_0000;
        const INPUT = 0b0100_0000;
        const NETWORKING = 0b1000_0000;
    }
}

/// Engine error
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error("Entity not found: {id}")]
    EntityNotFound { id: EntityId },
    
    #[error("Component not found")]
    ComponentNotFound,
    
    #[error("Unsupported operation: {operation}")]
    UnsupportedOperation { operation: String },
    
    #[error("Internal error: {message}")]
    Internal { message: String },
    
    #[error("Engine not initialized")]
    NotInitialized,
    
    #[error("Engine already shutdown")]
    AlreadyShutdown,
}

/// Engine binding trait
pub trait EngineBinding: Send + Sync {
    fn engine_id(&self) -> &str;
    fn engine_version(&self) -> &str;
    fn capabilities(&self) -> EngineCapabilities;
    
    fn entity_exists(&self, id: EntityId) -> Result<bool, EngineError>;
    fn get_entity(&self, id: EntityId) -> Result<Option<EntityRef>, EngineError>;
    fn create_entity(&mut self) -> Result<EntityId, EngineError>;
    fn destroy_entity(&mut self, id: EntityId) -> Result<(), EngineError>;
    
    fn pre_update(&mut self) -> Result<(), EngineError>;
    fn post_update(&mut self) -> Result<(), EngineError>;
    fn shutdown(&mut self) -> Result<(), EngineError>;
}
