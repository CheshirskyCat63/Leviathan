# ECR_FIRST_SLICE_BASELINE_CHECKLIST

**Document Type:** Implementation Planning
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Implementation Team

---

## Purpose

Document baseline before implementation. Define what changes. Define metrics to compare.

---

## Canonical Reference

This document aligns with:
- [ECR_FIRST_SLICE_IMPLEMENTATION_PLAN.md](ECR_FIRST_SLICE_IMPLEMENTATION_PLAN.md)
- [FIRST_SLICE_SUCCESS_CRITERIA.md](../canonical/FIRST_SLICE_SUCCESS_CRITERIA.md)

---

## Baseline Systems

### Selected Systems

| System | Purpose | Reason Selected |
|--------|---------|-----------------|
| `physics_step` | Update positions | Hot path, reads/writes multiple |
| `collision_detection` | Detect collisions | Hot path, reads/writes multiple |

**Count:** 2 systems

**Reason:** Minimal set that proves architecture.

---

### Current Implementation

#### physics_step

**Current signature:**
```rust
fn physics_step(world: &mut World) {
    let positions = world.get_storage::<Position>();
    let velocities = world.get_storage::<Velocity>();
    
    for (entity, pos) in positions.iter_mut() {
        if let Some(vel) = velocities.get(entity) {
            pos.x += vel.x;
            pos.y += vel.y;
        }
    }
}
```

**Access pattern:**
- Read: `Velocity`
- Write: `Position`

**Current path:** `&mut World` → get_storage

---

#### collision_detection

**Current signature:**
```rust
fn collision_detection(world: &mut World) {
    let positions = world.get_storage::<Position>();
    let collisions = world.get_storage_mut::<CollisionCache>();
    
    collisions.clear();
    
    for (e1, p1) in positions.iter() {
        for (e2, p2) in positions.iter() {
            if e1 != e2 && distance(p1, p2) < THRESHOLD {
                collisions.insert(e1, e2);
            }
        }
    }
}
```

**Access pattern:**
- Read: `Position`
- Write: `CollisionCache`

**Current path:** `&mut World` → get_storage/get_storage_mut

---

## Baseline Metrics

### Performance Metrics

| Metric | Current Value | Target |
|--------|---------------|--------|
| Frame time (baseline) | Measure | No > 5% regression |
| physics_step time | Measure | No > 5% regression |
| collision_detection time | Measure | No > 5% regression |

**Collection:** Run 1000 frames, average.

---

### Correctness Metrics

| Metric | Current Value | Target |
|--------|---------------|--------|
| Output correctness | Verify | Same after migration |
| Entity count | Verify | Same after migration |
| Collision count | Verify | Same after migration |

**Collection:** Run test scenario, compare output.

---

### Stability Metrics

| Metric | Current Value | Target |
|--------|---------------|--------|
| Crash count | 0 | 0 after migration |
| Panic count | 0 | 0 after migration |

**Collection:** Run 1-hour stress test.

---

## Storage Analysis

### Position Storage

| Property | Value |
|----------|-------|
| Type | `ComponentStorage<Position>` |
| Access | Read + Write |
| Size | 16 bytes (x, y) |
| Typical count | 100-1000 entities |

---

### Velocity Storage

| Property | Value |
|----------|-------|
| Type | `ComponentStorage<Velocity>` |
| Access | Read only |
| Size | 16 bytes (vx, vy) |
| Typical count | 100-1000 entities |

---

### CollisionCache Storage

| Property | Value |
|----------|-------|
| Type | `ComponentStorage<CollisionCache>` |
| Access | Write only |
| Size | Variable |
| Typical count | 0-100 entries |

---

## Migration Path

### Before (Current)

```
fn physics_step(world: &mut World) {
    // Direct access through &mut World
    let positions = world.get_storage_mut::<Position>();
    let velocities = world.get_storage::<Velocity>();
    // ...
}
```

**Problem:** System has full world access.

---

### After (Target)

```
#[system(
    phase = "simulation",
    reads = [Velocity],
    writes = [Position],
    parallel = true,
    hot = true,
)]
fn physics_step(view: PhysicsView) {
    // Access only through view
    for (entity, pos) in view.position.iter_mut() {
        if let Some(vel) = view.velocity.get(entity) {
            pos.x += vel.x;
            pos.y += vel.y;
        }
    }
}
```

**Solution:** System has only declared access.

---

## Baseline Checklist

### Pre-Implementation

| Item | Status | Notes |
|------|--------|-------|
| Systems identified | Done | physics_step, collision_detection |
| Access patterns documented | Done | See above |
| Baseline metrics collected | Pending | Run benchmark |
| Correctness verified | Pending | Run test scenario |
| Stability verified | Pending | Run stress test |

---

### Baseline Metrics Collection

**Command:**
```bash
cargo run --release --benchmark baseline
```

**Output:**
```
BASELINE METRICS
================
Frame time: X.XX ms
physics_step: X.XX ms
collision_detection: X.XX ms
Entity count: XXXX
Collision count: XXX
```

**Save to:** `baseline_metrics.txt`

---

### Correctness Verification

**Command:**
```bash
cargo test --test correctness_baseline
```

**Output:**
```
Entity positions: [list of positions]
Collision pairs: [list of pairs]
```

**Save to:** `baseline_correctness.txt`

---

### Stability Verification

**Command:**
```bash
cargo run --release --stress-test 3600
```

**Duration:** 1 hour

**Output:**
```
Frames executed: XXXXX
Crashes: 0
Panics: 0
```

**Save to:** `baseline_stability.txt`

---

## Migration Checklist

### For Each System

| Step | Action | Verification |
|------|--------|--------------|
| 1 | Document current signature | Code review |
| 2 | Document access pattern | Code review |
| 3 | Define contract | Contract review |
| 4 | Generate view | Compile check |
| 5 | Migrate to view | Compile check |
| 6 | Remove &mut World | Lint check |
| 7 | Verify correctness | Test |
| 8 | Measure performance | Benchmark |

---

## Comparison Template

### After Migration

```
MIGRATION COMPARISON
====================

System: physics_step
  Before: &mut World
  After: PhysicsView
  
  Performance:
    Before: X.XX ms
    After: X.XX ms
    Change: +/- X.X%
    
  Correctness:
    Output matches: YES/NO
    
System: collision_detection
  Before: &mut World
  After: CollisionView
  
  Performance:
    Before: X.XX ms
    After: X.XX ms
    Change: +/- X.X%
    
  Correctness:
    Output matches: YES/NO

OVERALL:
  Performance regression: YES/NO
  Correctness preserved: YES/NO
  Crashes introduced: YES/NO
```

---

## Pass Criteria

### Performance

| Metric | Threshold |
|--------|-----------|
| Frame time regression | ≤ 5% |
| Individual system regression | ≤ 5% |

### Correctness

| Metric | Threshold |
|--------|-----------|
| Output matches | 100% |
| Entity count matches | 100% |

### Stability

| Metric | Threshold |
|--------|-----------|
| Crashes | 0 |
| Panics | 0 |

---

## Document Status

| Section | Completion |
|---------|------------|
| Baseline Systems | 100% |
| Baseline Metrics | 100% |
| Storage Analysis | 100% |
| Migration Path | 100% |
| Checklists | 100% |

**Overall: 100%** — Baseline Checklist canonical
