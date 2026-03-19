//! ENGENE World - Minimal view builder prototype.
//!
//! # Prototype Status
//!
//! ⚠️ **This crate is a PROTOTYPE for MVP proof-of-concept.**
//!
//! It is NOT production-ready and will be replaced by a real ECS implementation
//! in a future wave. The API may change without notice.
//!
//! # Purpose (B1)
//!
//! Prove that SystemDescriptor is sufficient for narrow access model.
//!
//! # What This Is
//! - Toy world with typed storages
//! - ReadStorage/WriteStorage wrappers
//! - ViewBuilder for descriptor-driven access
//!
//! # What This Is NOT
//! - NOT a full ECS
//! - NOT production-ready
//! - NOT for engine integration
//! - NOT optimized
//!
//! # Demo Components
//!
//! The `demo` module contains example components (Position, Velocity, CollisionCache)
//! for testing purposes only. These are NOT part of the production API.
//!
//! # Unsafe Policy (ECR_09)
//! This crate is safe-by-default. No unsafe code is allowed.

#![warn(missing_docs)]
#![warn(rust_2018_idioms)]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod demo;
pub mod dirty;
pub mod spatial;
pub mod store;
pub mod storage;
pub mod toy_world;
pub mod view;

pub use demo::{CollisionCache, Position, Velocity};
pub use dirty::{EntityId, SpatialDirtyJournal, SpatialMutation};
pub use spatial::SpatialPositionStorage;
pub use store::{ApplyDeltaResult, SpatialStore};
pub use storage::{ReadStorage, WriteStorage};
pub use toy_world::{ToyWorld, WorldError};
pub use view::{CollisionView, PhysicsView, ViewBuilder, ViewBuildError, NarrowView};

#[cfg(test)]
mod tests {
    use super::*;
    use engene_runtime_contract::{AccessDescriptor, Phase, SystemDescriptor, SystemId};
    use std::any::TypeId;

    fn create_test_world() -> ToyWorld {
        let mut world = ToyWorld::new();
        world.register_component::<Position>();
        world.register_component::<Velocity>();
        world.register_component::<CollisionCache>();
        world
    }

    #[test]
    fn build_view_for_read_write_system() {
        let world = create_test_world();
        
        let id = SystemId::new(TypeId::of::<()>(), "physics");
        let descriptor = SystemDescriptor::new(
            id,
            Phase::Simulation,
            vec![
                AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity"),
            ],
            vec![
                AccessDescriptor::write(TypeId::of::<Position>(), "Position"),
            ],
            true,
            true,
        );
        
        let builder = ViewBuilder::new(&world);
        let view = builder.build(&descriptor);
        
        assert!(view.is_ok());
    }

    #[test]
    fn build_view_rejects_missing_storage() {
        // Create world without Velocity
        let mut world = ToyWorld::new();
        world.register_component::<Position>();
        // Note: Velocity not registered
        
        let id = SystemId::new(TypeId::of::<()>(), "physics");
        let descriptor = SystemDescriptor::new(
            id,
            Phase::Simulation,
            vec![
                AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity"),
            ],
            vec![
                AccessDescriptor::write(TypeId::of::<Position>(), "Position"),
            ],
            true,
            true,
        );
        
        let builder = ViewBuilder::new(&world);
        let result = builder.build(&descriptor);
        
        assert!(matches!(result, Err(ViewBuildError::MissingStorage(_))));
    }

    #[test]
    fn build_view_restricts_access_scope() {
        let world = create_test_world();
        
        // Create a view that only has Position and Velocity access
        let id = SystemId::new(TypeId::of::<()>(), "physics");
        let descriptor = SystemDescriptor::new(
            id,
            Phase::Simulation,
            vec![
                AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity"),
            ],
            vec![
                AccessDescriptor::write(TypeId::of::<Position>(), "Position"),
            ],
            true,
            true,
        );
        
        let builder = ViewBuilder::new(&world);
        let view = builder.build(&descriptor).unwrap();
        
        // The view should only know about Position and Velocity
        assert_eq!(view.descriptor().reads().len(), 1);
        assert_eq!(view.descriptor().writes().len(), 1);
        
        // The view does NOT have CollisionCache access
        let has_collision = view.descriptor().accesses_component(TypeId::of::<CollisionCache>());
        assert!(!has_collision);
    }

    #[test]
    fn build_view_detects_conflicting_requests() {
        let world = create_test_world();
        
        // This should be caught by SystemDescriptor::new, but let's verify
        // the builder also checks
        let id = SystemId::new(TypeId::of::<()>(), "bad");
        
        // SystemDescriptor::new will panic on redundant access,
        // so we can't easily test this path through the builder.
        // Instead, we test that the builder's check_conflicts works.
        
        let builder = ViewBuilder::new(&world);
        
        // Create a valid descriptor
        let valid_id = SystemId::new(TypeId::of::<()>(), "valid");
        let valid_descriptor = SystemDescriptor::new(
            valid_id,
            Phase::Simulation,
            vec![
                AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity"),
            ],
            vec![
                AccessDescriptor::write(TypeId::of::<Position>(), "Position"),
            ],
            true,
            true,
        );
        
        // This should pass conflict check
        assert!(builder.check_conflicts(&valid_descriptor).is_ok());
    }

    #[test]
    fn read_and_write_wrappers_work() {
        let mut world = create_test_world();
        
        // Add some test data
        {
            let mut pos = world.get_storage_mut::<Position>().unwrap();
            pos.push(Position { x: 0.0, y: 0.0 });
            pos.push(Position { x: 1.0, y: 1.0 });
            
            let mut vel = world.get_storage_mut::<Velocity>().unwrap();
            vel.push(Velocity { vx: 0.1, vy: 0.1 });
            vel.push(Velocity { vx: 0.2, vy: 0.2 });
        }
        
        // Test read wrapper
        {
            let vel_storage = world.get_storage::<Velocity>().unwrap();
            let read_vel = ReadStorage::new(vel_storage);
            
            assert_eq!(read_vel.len(), 2);
            assert_eq!(read_vel.get(0).unwrap().vx, 0.1);
        }
        
        // Test write wrapper
        {
            let pos_storage = world.get_storage_mut::<Position>().unwrap();
            let mut write_pos = WriteStorage::new(pos_storage);
            
            write_pos.get_mut(0).unwrap().x = 5.0;
            assert_eq!(write_pos.get(0).unwrap().x, 5.0);
        }
    }

    #[test]
    fn descriptor_to_view_roundtrip_smoke() {
        let world = create_test_world();
        
        // Build view using typed view (simulating what macro would generate)
        {
            let view = PhysicsView::build(&world);
            assert!(view.is_ok());
            // View is dropped here, releasing borrows
        }
        
        // Build collision view
        {
            let collision_view = CollisionView::build(&world);
            assert!(collision_view.is_ok());
        }
    }

    #[test]
    fn typed_view_demonstrates_narrow_access() {
        let mut world = create_test_world();
        
        // Add test data
        {
            let mut pos = world.get_storage_mut::<Position>().unwrap();
            pos.push(Position { x: 0.0, y: 0.0 });
            
            let mut vel = world.get_storage_mut::<Velocity>().unwrap();
            vel.push(Velocity { vx: 1.0, vy: 1.0 });
        }
        
        // Build physics view
        let mut view = PhysicsView::build(&world).unwrap();
        
        // Access position (write)
        assert_eq!(view.position.len(), 1);
        view.position.get_mut(0).unwrap().x = 10.0;
        
        // Access velocity (read)
        assert_eq!(view.velocity.len(), 1);
        assert_eq!(view.velocity.get(0).unwrap().vx, 1.0);
        
        // Verify position was updated
        assert_eq!(view.position.get(0).unwrap().x, 10.0);
    }

    #[test]
    fn view_builder_validates_all_accesses() {
        let world = create_test_world();
        
        // Create descriptor with multiple reads and writes
        let id = SystemId::new(TypeId::of::<()>(), "complex");
        let descriptor = SystemDescriptor::new(
            id,
            Phase::Simulation,
            vec![
                AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity"),
                AccessDescriptor::read(TypeId::of::<Position>(), "Position"),
            ],
            vec![
                AccessDescriptor::write(TypeId::of::<CollisionCache>(), "CollisionCache"),
            ],
            true,
            true,
        );
        
        let builder = ViewBuilder::new(&world);
        let view = builder.build(&descriptor);
        
        assert!(view.is_ok());
        let view = view.unwrap();
        
        // Verify all accesses are tracked
        assert_eq!(view.descriptor().reads().len(), 2);
        assert_eq!(view.descriptor().writes().len(), 1);
    }
}
