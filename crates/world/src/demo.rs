//! Demo components for view builder prototype.
//!
//! # Demo-Only
//!
//! ⚠️ **These are toy components for proving the narrow access model.**
//!
//! They are NOT part of the production API and may be removed or replaced
//! without notice.

/// Position component.
///
/// # Demo-Only
/// This is an example component for testing purposes only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

/// Velocity component.
///
/// # Demo-Only
/// This is an example component for testing purposes only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Velocity {
    pub vx: f32,
    pub vy: f32,
}

/// Collision cache component.
///
/// # Demo-Only
/// This is an example component for testing purposes only.
#[derive(Debug, Clone, Default)]
pub struct CollisionCache {
    pub collisions: Vec<(usize, usize)>,
}

impl CollisionCache {
    /// Create a new empty collision cache.
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Add a collision pair.
    pub fn add(&mut self, a: usize, b: usize) {
        self.collisions.push((a, b));
    }
    
    /// Clear the cache.
    pub fn clear(&mut self) {
        self.collisions.clear();
    }
}
