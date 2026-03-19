//! Integration tests for system macro.
//!
//! Tests the `#[system(...)]` attribute macro functionality.

use leviathan_macros::system;
use engene_runtime_contract::{Phase, SystemRegistry};

// Test components
struct Position;
struct Velocity;
struct CollisionCache;

#[test]
fn test_minimal_system() {
    #[system(phase = "update")]
    fn simple_system() {}
    
    // Get descriptor via function call
    let desc = simple_system_descriptor();
    
    // Check basic properties
    assert_eq!(desc.id().name(), "simple_system");
    assert_eq!(desc.phase(), Phase::Update);
    assert!(!desc.is_parallel());
    assert!(!desc.is_hot());
}

#[test]
fn test_system_with_reads() {
    #[system(
        phase = "simulation",
        reads = [Position, Velocity],
    )]
    fn read_system() {}
    
    let desc = read_system_descriptor();
    
    assert_eq!(desc.reads().len(), 2);
    assert_eq!(desc.writes().len(), 0);
}

#[test]
fn test_system_with_writes() {
    #[system(
        phase = "simulation",
        writes = [CollisionCache],
    )]
    fn write_system() {}
    
    let desc = write_system_descriptor();
    
    assert_eq!(desc.reads().len(), 0);
    assert_eq!(desc.writes().len(), 1);
}

#[test]
fn test_system_with_all_fields() {
    #[system(
        phase = "simulation",
        reads = [Position, Velocity],
        writes = [CollisionCache],
        parallel = true,
        hot = true,
    )]
    fn physics_system() {}
    
    let desc = physics_system_descriptor();
    
    assert_eq!(desc.phase(), Phase::Simulation);
    assert_eq!(desc.reads().len(), 2);
    assert_eq!(desc.writes().len(), 1);
    assert!(desc.is_parallel());
    assert!(desc.is_hot());
    assert_eq!(desc.access_count(), 3);
}

#[test]
fn test_descriptor_registration() {
    #[system(phase = "update", reads = [Position])]
    fn system_a() {}
    
    #[system(phase = "update", writes = [Velocity])]
    fn system_b() {}
    
    let mut registry = SystemRegistry::new();
    
    // Manual registration (no auto-registration magic)
    registry.register(system_a_descriptor()).unwrap();
    registry.register(system_b_descriptor()).unwrap();
    
    assert_eq!(registry.len(), 2);
    assert!(registry.contains(system_a_descriptor().id()));
    assert!(registry.contains(system_b_descriptor().id()));
}

#[test]
fn test_all_phases() {
    #[system(phase = "pre_update")]
    fn pre_system() {}
    
    #[system(phase = "update")]
    fn update_system() {}
    
    #[system(phase = "post_update")]
    fn post_system() {}
    
    #[system(phase = "simulation")]
    fn sim_system() {}
    
    #[system(phase = "render")]
    fn render_system() {}
    
    assert_eq!(pre_system_descriptor().phase(), Phase::PreUpdate);
    assert_eq!(update_system_descriptor().phase(), Phase::Update);
    assert_eq!(post_system_descriptor().phase(), Phase::PostUpdate);
    assert_eq!(sim_system_descriptor().phase(), Phase::Simulation);
    assert_eq!(render_system_descriptor().phase(), Phase::Render);
}
