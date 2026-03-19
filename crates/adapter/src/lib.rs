//! Host Adapter for ECR
//!
//! # Purpose
//! Provide minimal bridge between ECR contract system and host storage.
//!
//! # What This Is
//! - Capability query interface
//! - Storage binding interface
//! - Narrow access adapter
//!
//! # What This Is NOT
//! - NOT a full host abstraction
//! - NOT a generic ECS interface
//! - NOT for multithreading
//!
//! # Host Model
//! A "host" is any Rust system that provides data storage and execution context.
//! ENGENE is one host implementation, not the definition of the system.
//!
//! # Unsafe Policy (ECR_09)
//! This crate is safe-by-default. No unsafe code is allowed.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::any::TypeId;
use engene_runtime_contract::AccessDescriptor;

mod capability;
mod storage;
mod error;
mod mock;

pub use capability::{HostCapability, HostCapabilities};
pub use storage::{StorageBinding, StorageAccess};
pub use error::HostError;
pub use mock::MockAdapter;

/// Host adapter trait for ECR integration.
///
/// A "host" is any Rust system that provides data storage and execution context.
/// This trait defines the minimal interface needed for ECR to interact
/// with a host's storage system.
///
/// # Host Model
/// - Host can be a game engine (ENGENE, Bevy, etc.)
/// - Host can be a database
/// - Host can be a file system
/// - Host can be any Rust system with data
///
/// # Capabilities
/// Hosts report their capabilities via `capabilities()`.
/// ECR negotiates access based on reported capabilities.
pub trait HostAdapter {
    /// Query available capabilities.
    fn capabilities(&self) -> HostCapabilities;
    
    /// Check if a data type is available.
    fn has_data(&self, type_id: TypeId) -> bool;
    
    /// Get data name for diagnostics.
    fn data_name(&self, type_id: TypeId) -> Option<&str>;
    
    /// Bind storage for a specific access pattern.
    fn bind_storage(&mut self, access: &AccessDescriptor) -> Result<StorageBinding, HostError>;
    
    /// Validate that an access pattern is supported.
    fn validate_access(&self, access: &AccessDescriptor) -> Result<(), HostError>;
}

/// Null adapter for testing.
///
/// This adapter has no capabilities and rejects all access.
pub struct NullAdapter;

impl HostAdapter for NullAdapter {
    fn capabilities(&self) -> HostCapabilities {
        HostCapabilities::empty()
    }
    
    fn has_data(&self, _type_id: TypeId) -> bool {
        false
    }
    
    fn data_name(&self, _type_id: TypeId) -> Option<&str> {
        None
    }
    
    fn bind_storage(&mut self, _access: &AccessDescriptor) -> Result<StorageBinding, HostError> {
        Err(HostError::UnsupportedCapability)
    }
    
    fn validate_access(&self, _access: &AccessDescriptor) -> Result<(), HostError> {
        Err(HostError::UnsupportedCapability)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn null_adapter_has_no_capabilities() {
        let adapter = NullAdapter;
        assert!(adapter.capabilities().is_empty());
    }

    #[test]
    fn null_adapter_rejects_all_access() {
        let mut adapter = NullAdapter;
        let access = AccessDescriptor::read(TypeId::of::<()>(), "test");
        
        assert!(adapter.validate_access(&access).is_err());
        assert!(adapter.bind_storage(&access).is_err());
    }

    #[test]
    fn null_adapter_reports_no_data() {
        let adapter = NullAdapter;
        assert!(!adapter.has_data(TypeId::of::<()>()));
        assert!(adapter.data_name(TypeId::of::<()>()).is_none());
    }
}
