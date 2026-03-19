# ECR_FIRST_SLICE_IMPLEMENTATION_PLAN

**Document Type:** Implementation Planning
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Implementation Team

---

## Purpose

Define step-by-step implementation order for first vertical slice. No new architecture. Only frozen scope.

---

## Canonical Reference

This document aligns with:
- [FIRST_VERTICAL_SLICE_LOCK.md](../canonical/FIRST_VERTICAL_SLICE_LOCK.md)
- [ECR_MVP_BOUNDARY.md](ECR_MVP_BOUNDARY.md)

---

## Scope

**Implement:** 4 subsystems (minimal)

| Subsystem | Document | Purpose |
|-----------|----------|---------|
| System Contract DSL | ECR_01 | Declare system access |
| World Access Views | ECR_02 | Generate narrow access |
| Parallel Schedule Builder | ECR_04 | Build execution graph |
| Engine Telemetry Spine | ECR_08 | Measure execution |

**Not implement:** ECR_03, ECR_05, ECR_06, ECR_07, ECR_09, ECR_10

---

## Crates

### New Crates

| Crate | Purpose | Dependencies |
|-------|---------|--------------|
| `engene_runtime_contract` | Contract types, registry | none |
| `engene_macros` | Contract proc-macro | `engene_runtime_contract` |
| `engene_scheduler` | Schedule builder, executor | `engene_runtime_contract` |
| `engene_telemetry` | Timing, counters | none |

### Modified Crates

| Crate | Modification |
|-------|--------------|
| `engene_world` | Add view builder, adapter glue |

---

## Implementation Order

### Phase 1A: Contract Types (Day 1-2)

**Goal:** Define contract types.

**Files:**
```
engene_runtime_contract/
  src/
    lib.rs
    descriptor.rs
    access.rs
    registry.rs
```

**Types:**
- `SystemDescriptor`
- `AccessDescriptor`
- `SystemRegistry`

**Output:**
- Crate compiles
- Types defined
- Registry struct exists

**Verification:**
```bash
cargo build -p engene_runtime_contract
```

---

### Phase 1B: Contract Macro (Day 2-4)

**Goal:** Proc-macro for contract declaration.

**Files:**
```
engene_macros/
  src/
    lib.rs
    contract.rs
```

**Macro:**
```rust
#[system(
    phase = "simulation",
    reads = [Position, Velocity],
    writes = [CollisionCache],
    parallel = true,
    hot = true,
)]
fn physics_step(view: PhysicsView) { ... }
```

**Output:**
- Macro expands
- Generates `SystemDescriptor`
- Registers in registry

**Verification:**
```rust
let desc = physics_step::descriptor();
assert_eq!(desc.phase, Phase::Simulation);
assert_eq!(desc.reads.len(), 2);
```

---

### Phase 1C: Contract Registration (Day 4-5)

**Goal:** Static registration of contracts.

**Files:**
```
engene_runtime_contract/
  src/
    registry.rs
```

**Mechanism:**
- Static registry via inventory crate
- Or explicit registration in build script

**Output:**
- All systems registered
- Registry queryable

**Verification:**
```rust
let systems = SystemRegistry::all();
assert!(systems.len() > 0);
```

---

### Phase 2A: View Types (Day 5-7)

**Goal:** Define view types.

**Files:**
```
engene_runtime_contract/
  src/
    view.rs
```

**Types:**
- `ViewDescriptor`
- `ViewBuilder`

**Output:**
- Types defined
- Builder pattern

**Verification:**
```bash
cargo build -p engene_runtime_contract
```

---

### Phase 2B: View Generation (Day 7-10)

**Goal:** Generate view from contract.

**Files:**
```
engene_macros/
  src/
    view.rs
```

**Generated:**
```rust
pub struct PhysicsView {
    position: ReadStorage<Position>,
    velocity: ReadStorage<Velocity>,
    collision_cache: WriteStorage<CollisionCache>,
}
```

**Output:**
- View struct generated
- View builder generated

**Verification:**
```rust
let view = PhysicsView::from_world(&world);
// view only has access to declared components
```

---

### Phase 2C: View Enforcement (Day 10-12)

**Goal:** Enforce view boundaries.

**Files:**
```
engene_world/
  src/
    view_builder.rs
```

**Mechanism:**
- ViewBuilder constructs from world
- No &mut World to system
- Borrow checker enforces

**Output:**
- System receives view only
- No direct world access

**Verification:**
```rust
// Compile error if system tries &mut World
```

---

### Phase 3A: Schedule Types (Day 12-14)

**Goal:** Define schedule types.

**Files:**
```
engene_scheduler/
  src/
    lib.rs
    graph.rs
    batch.rs
```

**Types:**
- `ScheduleGraph`
- `ScheduleBatch`
- `ConflictDetector`

**Output:**
- Types defined
- Conflict detection logic

**Verification:**
```bash
cargo build -p engene_scheduler
```

---

### Phase 3B: Schedule Builder (Day 14-17)

**Goal:** Build schedule from contracts.

**Files:**
```
engene_scheduler/
  src/
    builder.rs
```

**Logic:**
1. Collect all system descriptors
2. Build dependency graph
3. Detect conflicts (read/write overlap)
4. Group into batches

**Output:**
- Schedule graph built
- Batches identified

**Verification:**
```rust
let schedule = ScheduleBuilder::from_registry(&registry);
assert!(schedule.batches.len() > 0);
```

---

### Phase 3C: Schedule Executor (Day 17-20)

**Goal:** Execute schedule.

**Files:**
```
engene_scheduler/
  src/
    executor.rs
```

**Logic:**
1. Execute batches in order
2. Within batch, execute in parallel if no conflicts
3. Insert barriers between conflicting batches

**Output:**
- Systems execute
- No deadlocks
- Parallel execution where possible

**Verification:**
```rust
executor.run(&schedule, &world);
// All systems executed
```

---

### Phase 4A: Telemetry Types (Day 20-21)

**Goal:** Define telemetry types.

**Files:**
```
engene_telemetry/
  src/
    lib.rs
    scope.rs
    buffer.rs
```

**Types:**
- `TelemetryScope`
- `TelemetryBuffer`
- `SystemTiming`

**Output:**
- Types defined
- Ring buffer for storage

**Verification:**
```bash
cargo build -p engene_telemetry
```

---

### Phase 4B: Timing Collection (Day 21-23)

**Goal:** Collect system timing.

**Files:**
```
engene_telemetry/
  src/
    timing.rs
```

**Mechanism:**
- Record start time
- Record end time
- Store in buffer

**Output:**
- Per-system timing
- Per-batch timing

**Verification:**
```rust
let timing = telemetry.get_timing("physics_step");
assert!(timing.duration_ns > 0);
```

---

### Phase 4C: Telemetry Dump (Day 23-24)

**Goal:** Output telemetry data.

**Files:**
```
engene_telemetry/
  src/
    dump.rs
```

**Format:**
```
System: physics_step
  Duration: 2.5ms
  Batch: 1
  Parallel: true

System: collision_detection
  Duration: 1.8ms
  Batch: 1
  Parallel: true

Batch 1 Total: 2.5ms (parallel)
```

**Output:**
- Text dump to stdout
- Or JSON to file

**Verification:**
```bash
cargo run -- --dump-telemetry
```

---

### Phase 5: Integration (Day 24-28)

**Goal:** Integrate all components.

**Files:**
```
engene_world/
  src/
    integration.rs
```

**Integration:**
1. Register contracts
2. Build views
3. Build schedule
4. Execute with telemetry

**Output:**
- End-to-end working

**Verification:**
```bash
cargo test -p engene_world --test integration
```

---

## Milestones

| Milestone | Day | Deliverable |
|-----------|-----|-------------|
| M1 | 5 | Contract macro works |
| M2 | 12 | View generation works |
| M3 | 20 | Schedule execution works |
| M4 | 24 | Telemetry collection works |
| M5 | 28 | Integration complete |

---

## Dependencies

```
engene_runtime_contract
    ↑
engene_macros
    ↑
engene_scheduler → engene_runtime_contract
    ↑
engene_world
    ↑
engene_telemetry
```

---

## Verification Gates

### Gate 1 (Day 5)

- [ ] Contract macro compiles
- [ ] Contract generates descriptor
- [ ] Descriptor dump works

### Gate 2 (Day 12)

- [ ] View generates from contract
- [ ] System receives view
- [ ] No &mut World access

### Gate 3 (Day 20)

- [ ] Schedule builds
- [ ] Schedule executes
- [ ] No deadlocks

### Gate 4 (Day 24)

- [ ] Telemetry collects
- [ ] Telemetry dumps
- [ ] All systems timed

### Gate 5 (Day 28)

- [ ] Integration test passes
- [ ] Baseline comparison passes
- [ ] No crashes

---

## Risk Mitigation

| Risk | Mitigation |
|------|------------|
| Macro complexity | Start minimal, expand later |
| Borrow checker | Use proven patterns |
| Deadlocks | Simple conflict detection first |
| Performance regression | Baseline measurement |

---

## Document Status

| Section | Completion |
|---------|------------|
| Scope | 100% |
| Crates | 100% |
| Implementation Order | 100% |
| Milestones | 100% |
| Verification Gates | 100% |

**Overall: 100%** — Implementation Plan canonical
