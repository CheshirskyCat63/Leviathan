//! Integration test demonstrating descriptor-to-view path.
//!
//! This test proves that a macro-generated SystemDescriptor
//! can be used to build a narrow view into the world.

use engene_runtime_contract::SystemRegistry;
use engene_world::{CollisionCache, Position, Velocity, ToyWorld, ViewBuilder, PhysicsView, CollisionView};
use leviathan_macros::system;

// Define systems using the macro
#[system(
    phase = "simulation",
    reads = [Velocity],
    writes = [Position],
    parallel = true,
    hot = true,
)]
fn physics_step() {}

#[system(
    phase = "simulation",
    reads = [Position],
    writes = [CollisionCache],
    parallel = true,
    hot = true,
)]
fn collision_detection() {}

#[test]
fn test_macro_descriptor_to_view() {
    // Create toy world
    let mut world = ToyWorld::new();
    world.register_component::<Position>();
    world.register_component::<Velocity>();
    world.register_component::<CollisionCache>();
    
    // Get descriptors from macro-generated functions
    let physics_desc = physics_step_descriptor();
    let collision_desc = collision_detection_descriptor();
    
    // Register descriptors
    let mut registry = SystemRegistry::new();
    registry.register(physics_desc.clone()).unwrap();
    registry.register(collision_desc.clone()).unwrap();
    
    // Build views using ViewBuilder
    let builder = ViewBuilder::new(&world);
    
    // Physics view should build successfully
    let physics_view_result = builder.build(&physics_desc);
    assert!(physics_view_result.is_ok());
    
    // Collision view should build successfully
    let collision_view_result = builder.build(&collision_desc);
    assert!(collision_view_result.is_ok());
    
    // Verify the views have correct access patterns
    let physics_view = physics_view_result.unwrap();
    assert_eq!(physics_view.descriptor().reads().len(), 1);
    assert_eq!(physics_view.descriptor().writes().len(), 1);
    
    let collision_view = collision_view_result.unwrap();
    assert_eq!(collision_view.descriptor().reads().len(), 1);
    assert_eq!(collision_view.descriptor().writes().len(), 1);
}

#[test]
fn test_typed_views_from_descriptor() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();
    world.register_component::<Velocity>();
    world.register_component::<CollisionCache>();
    
    // Add test data directly to world first
    {
        let mut pos = world.get_storage_mut::<Position>().unwrap();
        pos.push(Position { x: 0.0, y: 0.0 });
        
        let mut vel = world.get_storage_mut::<Velocity>().unwrap();
        vel.push(Velocity { vx: 1.0, vy: 1.0 });
    }
    
    // Build typed views
    {
        let mut physics_view = PhysicsView::build(&world).unwrap();
        
        // Access data (position is writable, velocity is read-only)
        assert_eq!(physics_view.position.len(), 1);
        assert_eq!(physics_view.velocity.len(), 1);
        
        // Modify position
        physics_view.position.get_mut(0).unwrap().x = 10.0;
    }
    
    // Build collision view
    {
        let mut collision_view = CollisionView::build(&world).unwrap();
        
        // Access position (read-only)
        assert_eq!(collision_view.position.len(), 1);
        
        // Write to collision cache
        collision_view.collision_cache.push(CollisionCache::new());
        assert_eq!(collision_view.collision_cache.len(), 1);
    }
}

#[test]
fn test_descriptor_validates_world_compatibility() {
    // Create world without CollisionCache
    let mut world = ToyWorld::new();
    world.register_component::<Position>();
    world.register_component::<Velocity>();
    // Note: CollisionCache NOT registered
    
    // Get collision descriptor
    let collision_desc = collision_detection_descriptor();
    
    // Build view should fail because CollisionCache is missing
    let builder = ViewBuilder::new(&world);
    let result = builder.build(&collision_desc);
    
    assert!(result.is_err());
}
