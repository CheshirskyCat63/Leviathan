//! World Atomic Tests
//!
//! Level: L1 (component/subsystem)
//! Domain: world
//! Speed: quick
//!
//! Tests for world state, component storage, and mutation correctness.

#![cfg(test)]

use engene_world::{Position, ToyWorld, Velocity, WorldError};

// ============================================================
// Component Lifecycle Tests
// ============================================================

#[test]
fn l1_world_component_registration_creates_storage() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    assert!(world.has_component::<Position>());
}

#[test]
fn l1_world_multiple_components_registered() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();
    world.register_component::<Velocity>();

    assert!(world.has_component::<Position>());
    assert!(world.has_component::<Velocity>());
}

#[test]
fn l1_world_missing_storage_returns_error() {
    let world = ToyWorld::new();

    let result = world.get_storage::<Position>();
    assert!(matches!(result, Err(WorldError::MissingStorage(_))));
}

// ============================================================
// Storage Access Tests
// ============================================================

#[test]
fn l1_world_storage_insert_and_read() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage.push(Position { x: 1.0, y: 2.0 });
    }

    let storage = world.get_storage::<Position>().unwrap();
    assert_eq!(storage.len(), 1);
    assert_eq!(storage[0].x, 1.0);
}

#[test]
fn l1_world_storage_update_correct() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage.push(Position { x: 0.0, y: 0.0 });
    }

    {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage[0].x = 5.0;
        storage[0].y = 10.0;
    }

    let storage = world.get_storage::<Position>().unwrap();
    assert_eq!(storage[0].x, 5.0);
    assert_eq!(storage[0].y, 10.0);
}

#[test]
fn l1_world_storage_remove_correct() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage.push(Position { x: 1.0, y: 1.0 });
        storage.push(Position { x: 2.0, y: 2.0 });
        storage.push(Position { x: 3.0, y: 3.0 });
    }

    {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage.remove(1); // Remove middle element
    }

    let storage = world.get_storage::<Position>().unwrap();
    assert_eq!(storage.len(), 2);
    assert_eq!(storage[0].x, 1.0);
    assert_eq!(storage[1].x, 3.0);
}

// ============================================================
// Borrowing Rules Tests
// ============================================================

#[test]
fn l1_world_double_mut_borrow_fails() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    let _borrow1 = world.get_storage_mut::<Position>().unwrap();

    // Second borrow should fail
    let result = world.get_storage_mut::<Position>();
    assert!(matches!(result, Err(WorldError::AlreadyBorrowedMutably(_))));
}

#[test]
fn l1_world_read_during_mut_borrow_fails() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    let _borrow_mut = world.get_storage_mut::<Position>().unwrap();

    // Read borrow should fail
    let result = world.get_storage::<Position>();
    assert!(matches!(result, Err(WorldError::AlreadyBorrowedMutably(_))));
}

#[test]
fn l1_world_multiple_reads_allowed() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage.push(Position { x: 1.0, y: 1.0 });
    }

    let _borrow1 = world.get_storage::<Position>().unwrap();
    let _borrow2 = world.get_storage::<Position>().unwrap();

    // Multiple reads should succeed
}

// ============================================================
// Repeated Mutation Tests
// ============================================================

#[test]
fn l1_world_repeated_insert_no_corruption() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    for i in 0..100 {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage.push(Position {
            x: i as f32,
            y: i as f32,
        });
    }

    let storage = world.get_storage::<Position>().unwrap();
    assert_eq!(storage.len(), 100);

    // Verify no corruption
    for i in 0..100 {
        assert_eq!(storage[i].x, i as f32);
    }
}

#[test]
fn l1_world_repeated_update_no_corruption() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    // Initial insert
    {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage.push(Position { x: 0.0, y: 0.0 });
    }

    // Repeated updates
    for i in 0..100 {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        storage[0].x = i as f32;
        storage[0].y = i as f32;
    }

    let storage = world.get_storage::<Position>().unwrap();
    assert_eq!(storage[0].x, 99.0);
    assert_eq!(storage[0].y, 99.0);
}

#[test]
fn l1_world_repeated_clear_and_refill() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    for iteration in 0..10 {
        // Fill
        {
            let mut storage = world.get_storage_mut::<Position>().unwrap();
            for i in 0..10 {
                storage.push(Position {
                    x: (iteration * 10 + i) as f32,
                    y: 0.0,
                });
            }
        }

        // Clear
        {
            let mut storage = world.get_storage_mut::<Position>().unwrap();
            storage.clear();
        }
    }

    let storage = world.get_storage::<Position>().unwrap();
    assert_eq!(storage.len(), 0);
}

// ============================================================
// Multiple Component Types Tests
// ============================================================

#[test]
fn l1_world_multiple_components_independent() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();
    world.register_component::<Velocity>();

    {
        let mut pos = world.get_storage_mut::<Position>().unwrap();
        pos.push(Position { x: 1.0, y: 1.0 });
    }

    {
        let mut vel = world.get_storage_mut::<Velocity>().unwrap();
        vel.push(Velocity { vx: 0.5, vy: 0.5 });
    }

    let pos = world.get_storage::<Position>().unwrap();
    let vel = world.get_storage::<Velocity>().unwrap();

    assert_eq!(pos.len(), 1);
    assert_eq!(vel.len(), 1);
}

#[test]
fn l1_world_cross_component_borrow_allowed() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();
    world.register_component::<Velocity>();

    {
        let mut pos = world.get_storage_mut::<Position>().unwrap();
        pos.push(Position { x: 1.0, y: 1.0 });
    }

    {
        let mut vel = world.get_storage_mut::<Velocity>().unwrap();
        vel.push(Velocity { vx: 0.5, vy: 0.5 });
    }

    // Borrow different components simultaneously
    let pos = world.get_storage::<Position>().unwrap();
    let mut vel = world.get_storage_mut::<Velocity>().unwrap();

    vel[0].vx = pos[0].x;

    assert_eq!(vel[0].vx, 1.0);
}

// ============================================================
// Performance-Aware Tests
// ============================================================

#[test]
fn l1_world_storage_access_is_constant_time() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    // Fill with 1000 elements
    {
        let mut storage = world.get_storage_mut::<Position>().unwrap();
        for i in 0..1000 {
            storage.push(Position {
                x: i as f32,
                y: i as f32,
            });
        }
    }

    // Measure access time
    let start = std::time::Instant::now();
    for _ in 0..10000 {
        let storage = world.get_storage::<Position>().unwrap();
        let _ = storage[500];
    }
    let elapsed = start.elapsed();

    // 10000 accesses should be < 10ms
    assert!(
        elapsed < std::time::Duration::from_millis(10),
        "Storage access too slow: {:?}",
        elapsed
    );
}

#[test]
fn l1_world_insert_is_amortized_constant() {
    let mut world = ToyWorld::new();
    world.register_component::<Position>();

    let mut times = Vec::new();

    for i in 0..100 {
        let start = std::time::Instant::now();
        {
            let mut storage = world.get_storage_mut::<Position>().unwrap();
            storage.push(Position {
                x: i as f32,
                y: i as f32,
            });
        }
        times.push(start.elapsed().as_nanos());
    }

    // Last insertions should not be significantly slower than first
    let first_10_avg: u128 = times[..10].iter().sum::<u128>() / 10;
    let last_10_avg: u128 = times[90..].iter().sum::<u128>() / 10;

    assert!(
        last_10_avg < first_10_avg * 10,
        "Insert time growing: first_avg={}ns, last_avg={}ns",
        first_10_avg, last_10_avg
    );
}
