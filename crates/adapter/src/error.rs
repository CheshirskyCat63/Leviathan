//! Host error types.

use std::fmt;

/// Host error type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostError {
    /// Requested capability not supported by host.
    UnsupportedCapability,
    
    /// Data type not found in host.
    DataNotFound(String),
    
    /// Access pattern not supported.
    UnsupportedAccess(String),
    
    /// Storage binding failed.
    BindingFailed(String),
    
    /// Host not initialized.
    NotInitialized,
    
    /// Host already shutdown.
    AlreadyShutdown,
}

impl fmt::Display for HostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HostError::UnsupportedCapability => {
                write!(f, "Unsupported capability")
            }
            HostError::DataNotFound(name) => {
                write!(f, "Data not found: {}", name)
            }
            HostError::UnsupportedAccess(msg) => {
                write!(f, "Unsupported access: {}", msg)
            }
            HostError::BindingFailed(msg) => {
                write!(f, "Binding failed: {}", msg)
            }
            HostError::NotInitialized => {
                write!(f, "Host not initialized")
            }
            HostError::AlreadyShutdown => {
                write!(f, "Host already shutdown")
            }
        }
    }
}

impl std::error::Error for HostError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display() {
        assert_eq!(
            HostError::UnsupportedCapability.to_string(),
            "Unsupported capability"
        );
        
        assert_eq!(
            HostError::DataNotFound("Position".to_string()).to_string(),
            "Data not found: Position"
        );
    }

    #[test]
    fn error_is_std_error() {
        fn assert_error<E: std::error::Error>() {}
        assert_error::<HostError>();
    }
}
