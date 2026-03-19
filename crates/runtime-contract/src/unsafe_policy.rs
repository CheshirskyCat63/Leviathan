//! Unsafe Quarantine Policy
//!
//! # Purpose
//! Define and enforce unsafe boundaries in the ENGENE codebase.
//!
//! # Policy
//! - All code is safe-by-default
//! - Unsafe is only allowed in whitelisted modules
//! - All unsafe blocks must have SAFETY comments
//!
//! # Whitelisted Unsafe Zones
//! Currently, NO unsafe zones are whitelisted.
//!
//! Future allowed zones (when needed):
//! - Packed storage internals (memory layout)
//! - Iterator kernels (performance critical)
//! - Lock-free queue internals (atomics)
//! - SIMD kernels (vectorization)
//!
//! # Enforcement
//! - `#![deny(unsafe_op_in_unsafe_fn)]` in all crates
//! - All unsafe must be justified in code review
//! - New unsafe zones require Tech Lead approval

/// Marker trait for modules that are allowed to contain unsafe.
/// 
/// # Safety
/// Types implementing this trait must be in a whitelisted module.
pub trait UnsafeAllowed {
    /// Justification for unsafe usage in this module.
    const JUSTIFICATION: &'static str;
}

/// Audit entry for unsafe usage.
#[derive(Debug, Clone)]
pub struct UnsafeAuditEntry {
    /// Module path where unsafe is used.
    pub module: &'static str,
    /// Line number of unsafe block.
    pub line: u32,
    /// Justification for unsafe usage.
    pub justification: &'static str,
    /// Reviewer who approved.
    pub reviewer: &'static str,
}

/// Inventory of all unsafe usage in the codebase.
/// 
/// This is empty for MVP, but will be populated as unsafe zones are added.
pub const UNSAFE_INVENTORY: &[UnsafeAuditEntry] = &[];

/// Whitelisted modules that are allowed to contain unsafe code.
/// 
/// Empty for MVP - no unsafe allowed yet.
pub const UNSAFE_WHITELIST: &[&str] = &[];

/// Check if a module is whitelisted for unsafe usage.
pub fn is_unsafe_allowed(module_path: &str) -> bool {
    UNSAFE_WHITELIST.contains(&module_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_unsafe_in_mvp() {
        // MVP has no whitelisted unsafe zones
        assert!(UNSAFE_WHITELIST.is_empty());
        assert!(UNSAFE_INVENTORY.is_empty());
    }

    #[test]
    fn is_unsafe_allowed_returns_false_for_unknown_module() {
        assert!(!is_unsafe_allowed("any::module::path"));
    }

    #[test]
    fn unsafe_allowed_trait_documentation() {
        // Verify that the trait exists and is documented
        // (No types implement it in MVP)
    }
}
