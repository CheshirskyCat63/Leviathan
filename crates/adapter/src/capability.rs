//! Host capability definitions.

use std::fmt;

bitflags::bitflags! {
    /// Host capabilities for adapter negotiation.
    ///
    /// A "host" is any Rust system that provides data storage.
    /// Capabilities describe what the host can do.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct HostCapabilities: u32 {
        /// No capabilities
        const NONE = 0b0000;
        /// Can read data
        const READ_DATA = 0b0001;
        /// Can write data
        const WRITE_DATA = 0b0010;
        /// Can access resources (singleton data)
        const RESOURCES = 0b0100;
        /// Has entity-like concept (optional)
        const ENTITIES = 0b1000;
    }
}

/// Single host capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostCapability {
    /// Can read data
    ReadData,
    /// Can write data
    WriteData,
    /// Can access resources
    Resources,
    /// Has entity-like concept
    Entities,
}

impl HostCapability {
    /// Convert to bitflag.
    pub fn to_flag(&self) -> HostCapabilities {
        match self {
            HostCapability::ReadData => HostCapabilities::READ_DATA,
            HostCapability::WriteData => HostCapabilities::WRITE_DATA,
            HostCapability::Resources => HostCapabilities::RESOURCES,
            HostCapability::Entities => HostCapabilities::ENTITIES,
        }
    }
}

impl fmt::Display for HostCapability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HostCapability::ReadData => write!(f, "read_data"),
            HostCapability::WriteData => write!(f, "write_data"),
            HostCapability::Resources => write!(f, "resources"),
            HostCapability::Entities => write!(f, "entities"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capabilities_can_be_combined() {
        let caps = HostCapabilities::READ_DATA | HostCapabilities::WRITE_DATA;
        
        assert!(caps.contains(HostCapabilities::READ_DATA));
        assert!(caps.contains(HostCapabilities::WRITE_DATA));
        assert!(!caps.contains(HostCapabilities::ENTITIES));
    }

    #[test]
    fn capability_to_flag() {
        assert_eq!(
            HostCapability::ReadData.to_flag(),
            HostCapabilities::READ_DATA
        );
        assert_eq!(
            HostCapability::WriteData.to_flag(),
            HostCapabilities::WRITE_DATA
        );
    }

    #[test]
    fn empty_capabilities() {
        let caps = HostCapabilities::NONE;
        assert!(caps.is_empty());
    }
}
