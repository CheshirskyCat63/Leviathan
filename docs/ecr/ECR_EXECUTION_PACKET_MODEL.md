# ECR Execution Packet Model

**Document Type:** Canonical Architecture Specification
**Status:** Canonical
**Version:** 1.0.0
**Date:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Architects

---

## Purpose

Define how authored Rust systems become **execution packets** — normalized, validated, safe units of work for host execution.

---

## Core Concept

### Execution Packet

An **execution packet** is a normalized unit of work that:
- Contains a system to execute
- Has validated access grants
- Has resolved dependencies
- Is ready for host dispatch

### Why Packets?

| Without Packets | With Packets |
|-----------------|--------------|
| Arbitrary execution | Ordered execution |
| Direct access | Narrow access |
| Unknown dependencies | Explicit dependencies |
| No parallelism guarantee | Safe parallelism |
| Unbounded overhead | Bounded overhead |

---

## Packet Lifecycle

### Full Lifecycle

```
┌─────────────────────────────────────────────────────────┐
│                    1. AUTHORED SYSTEM                    │
│                                                         │
│  #[system(reads = [Velocity], writes = [Position])]     │
│  fn physics(vel: View<Velocity>, mut pos: ViewMut<...>) │
│                                                         │
└──────────────────────────┬──────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                  2. CONTRACT EXTRACTION                  │
│                                                         │
│  leviathan-macros:                                      │
│  - Parse attributes                                     │
│  - Extract access patterns                              │
│  - Build SystemDescriptor                               │
│                                                         │
└──────────────────────────┬──────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                   3. DESCRIPTOR MODEL                    │
│                                                         │
│  SystemDescriptor:                                      │
│  - id: SystemId                                         │
│  - phase: Phase::Simulation                             │
│  - reads: [AccessDescriptor::read(Velocity)]            │
│  - writes: [AccessDescriptor::write(Position)]          │
│  - parallel: true                                       │
│  - hot: true                                            │
│                                                         │
└──────────────────────────┬──────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                   4. REGISTRY STORAGE                    │
│                                                         │
│  SystemRegistry:                                        │
│  - Store descriptor                                     │
│  - Validate uniqueness                                  │
│  - Build dependency graph                               │
│                                                         │
└──────────────────────────┬──────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                   5. SCHEDULE PLANNING                   │
│                                                         │
│  Scheduler:                                             │
│  - Group by phase                                       │
│  - Detect conflicts                                     │
│  - Build batches                                        │
│  - Create SchedulePlan                                  │
│                                                         │
└──────────────────────────┬──────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                   6. EXECUTION PACKET                    │
│                                                         │
│  ExecutionPacket:                                       │
│  - system_id: SystemId                                  │
│  - phase: Phase                                         │
│  - access_grants: [StorageBinding]                      │
│  - dependencies: [SystemId]                             │
│  - parallel_safe: bool                                  │
│  - batch_id: BatchId                                    │
│                                                         │
└──────────────────────────┬──────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                 7. HOST ADAPTER PREPARATION              │
│                                                         │
│  HostAdapter:                                           │
│  - Validate capabilities                                │
│  - Prepare storage bindings                              │
│  - Create narrow views                                  │
│  - Build HostWorkItem                                   │
│                                                         │
└──────────────────────────┬──────────────────────────────┘
                           │
                           ▼
┌─────────────────────────────────────────────────────────┐
│                    8. HOST DISPATCH                      │
│                                                         │
│  Host:                                                  │
│  - Execute system function                              │
│  - Use narrow views                                     │
│  - Respect access grants                                │
│  - Report timing                                        │
│                                                         │
└─────────────────────────────────────────────────────────┘
```

---

## Packet Structure

### ExecutionPacket

```rust
/// Normalized unit of work for host execution.
pub struct ExecutionPacket {
    /// System identifier.
    pub system_id: SystemId,
    
    /// Execution phase.
    pub phase: Phase,
    
    /// Granted access to host storage.
    pub access_grants: Vec<StorageBinding>,
    
    /// Systems that must complete before this one.
    pub dependencies: Vec<SystemId>,
    
    /// Whether this packet can run in parallel with others.
    pub parallel_safe: bool,
    
    /// Batch this packet belongs to.
    pub batch_id: BatchId,
    
    /// System function pointer.
    pub system_fn: SystemFn,
    
    /// Whether this is a hot path.
    pub hot: bool,
}
```

### StorageBinding

```rust
/// Granted access to host storage.
pub struct StorageBinding {
    /// Data type being accessed.
    pub data_type: TypeId,
    
    /// Human-readable name.
    pub data_name: String,
    
    /// Read or write access.
    pub access: StorageAccess,
    
    /// Host-specific handle (opaque to ECR).
    pub host_handle: Option<HostHandle>,
}
```

### SystemFn

```rust
/// Function pointer for system execution.
pub type SystemFn = fn(&ExecutionContext) -> Result<(), SystemError>;
```

---

## Packet Creation

### Step 1: Contract Extraction

**Input:** Authored Rust function with `#[system]` attribute

**Output:** `SystemDescriptor`

**Mechanism:**
- Macro parses function signature
- Extracts access patterns from attributes
- Determines phase from context
- Builds descriptor

```rust
// Input
#[system(reads = [Velocity], writes = [Position], phase = "simulation")]
fn physics(vel: View<Velocity>, mut pos: ViewMut<Position>) {
    // ...
}

// Output
SystemDescriptor {
    id: SystemId::new(TypeId::of::<physics>(), "physics"),
    phase: Phase::Simulation,
    reads: vec![AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity")],
    writes: vec![AccessDescriptor::write(TypeId::of::<Position>(), "Position")],
    parallel: true,
    hot: true,
}
```

---

### Step 2: Registry Storage

**Input:** `SystemDescriptor`

**Output:** Stored in `SystemRegistry`

**Mechanism:**
- Validate uniqueness (no duplicate system IDs)
- Check for conflicts in registry
- Store for later scheduling

```rust
let mut registry = SystemRegistry::new();
registry.register(physics_descriptor)?;
```

---

### Step 3: Schedule Planning

**Input:** `SystemRegistry`

**Output:** `SchedulePlan`

**Mechanism:**
- Group systems by phase
- Build conflict graph from access patterns
- Create batches of non-conflicting systems
- Order batches by dependencies

```rust
let plan = SchedulePlan::build(&registry)?;

// Plan contains:
// - Phase 1: PreUpdate systems
// - Phase 2: Update systems
// - Phase 3: Simulation systems (including physics)
// - Phase 4: PostUpdate systems
// - Phase 5: Render systems
```

---

### Step 4: Packet Assembly

**Input:** `SchedulePlan`, `SystemRegistry`

**Output:** `Vec<ExecutionPacket>`

**Mechanism:**
- For each system in plan:
  - Create packet with system ID
  - Add phase
  - Resolve dependencies
  - Determine parallel safety
  - Assign batch ID

```rust
let packets = plan.build_packets(&registry)?;

// Each packet is ready for host dispatch
```

---

### Step 5: Access Grant Preparation

**Input:** `ExecutionPacket`, `HostAdapter`

**Output:** Packet with `access_grants` filled

**Mechanism:**
- For each access in system:
  - Request binding from host adapter
  - Validate capability
  - Store binding in packet

```rust
for access in system.reads().iter().chain(system.writes().iter()) {
    let binding = host_adapter.bind_storage(access)?;
    packet.access_grants.push(binding);
}
```

---

## Packet Dispatch

### Dispatch Algorithm

```
1. For each phase in order:
   a. Get all packets for phase
   b. Group by batch
   c. For each batch:
      - If parallel_safe: dispatch all packets concurrently
      - If not parallel_safe: dispatch packets sequentially
   d. Wait for batch completion
   e. Collect telemetry
2. Report results
```

### Parallel Dispatch

```
Batch 1 (parallel):
  ├── Packet A (reads: X, writes: Y)
  ├── Packet B (reads: X, writes: Z)
  └── Packet C (reads: Y, writes: W)
  
All three run concurrently because:
- A writes Y, C reads Y → conflict? No, A and C in same batch
- Wait, this is wrong. Let me reconsider.

Actually:
- A writes Y, C reads Y → CONFLICT
- A and C cannot be in same parallel batch

Correct grouping:
Batch 1 (parallel):
  ├── Packet A (reads: X, writes: Y)
  └── Packet B (reads: X, writes: Z)  # No conflict with A
  
Batch 2 (sequential after batch 1):
  └── Packet C (reads: Y, writes: W)  # Y available after A
```

### Conflict Detection

```rust
fn can_run_in_parallel(a: &ExecutionPacket, b: &ExecutionPacket) -> bool {
    for grant_a in &a.access_grants {
        for grant_b in &b.access_grants {
            if grant_a.data_type == grant_b.data_type {
                // Same data type
                if grant_a.access.is_write() || grant_b.access.is_write() {
                    // At least one is writing
                    return false; // Conflict
                }
            }
        }
    }
    true // No conflict
}
```

---

## Packet Properties

### Safety Properties

| Property | Guarantee |
|----------|-----------|
| No data races | Parallel packets don't conflict |
| No use-after-free | Host owns storage lifetime |
| No null pointers | All bindings validated |
| No unvalidated access | All access goes through adapter |

### Performance Properties

| Property | Guarantee |
|----------|-----------|
| Zero allocation in hot path | Packets pre-allocated |
| Bounded overhead | Fixed work per packet |
| Minimal indirection | Direct function pointers |
| No hidden work | All work explicit |

### Correctness Properties

| Property | Guarantee |
|----------|-----------|
| Dependencies respected | Order enforced |
| Capabilities checked | Invalid access rejected |
| Phase ordering | Phases run in order |
| Batching correct | Conflicts avoided |

---

## Packet vs Direct Execution

### Direct Execution (Without ECR)

```rust
// System has full access
fn physics(world: &mut World) {
    // Can access anything
    let vel = world.get_mut::<Velocity>(entity);
    let pos = world.get_mut::<Position>(entity);
    let health = world.get_mut::<Health>(entity); // Not needed!
    
    // No ordering guarantee
    // No parallelism guarantee
    // No overhead measurement
}
```

### Packet Execution (With ECR)

```rust
// System has narrow access
fn physics(ctx: &ExecutionContext) {
    // Only access what was declared
    let vel = ctx.view::<Velocity>();  // OK
    let pos = ctx.view_mut::<Position>();  // OK
    let health = ctx.view::<Health>();  // ERROR: Not declared
    
    // Ordering guaranteed
    // Parallelism safe
    // Overhead measured
}
```

---

## Packet Metrics

### Per-Packet Metrics

| Metric | Description |
|--------|-------------|
| Execution time | Time to run system |
| Access count | Number of storage bindings |
| Dependency count | Number of dependencies |
| Parallel batch size | How many packets ran together |

### Aggregate Metrics

| Metric | Description |
|--------|-------------|
| Phase time | Total time for phase |
| Batch efficiency | Parallel vs sequential ratio |
| Conflict rate | How often conflicts detected |
| Overhead | ECR cost vs system cost |

---

## Packet Lifecycle Management

### Creation

- Packets created at schedule build time
- Created once, reused each frame
- No per-frame allocation

### Storage

- Packets stored in `SchedulePlan`
- Immutable after creation
- Shared across frames

### Dispatch

- Packets dispatched each frame
- Dispatch is zero-allocation
- Dispatch respects dependencies

### Cleanup

- No cleanup needed
- Packets live as long as schedule
- Schedule lives as long as app

---

## Packet and Host Interaction

### Host Responsibilities

| Task | Host Does |
|------|-----------|
| Provide storage | Own data |
| Execute function | Run system |
| Respect bindings | Use narrow views |
| Report timing | Return metrics |

### ECR Responsibilities

| Task | ECR Does |
|------|-----------|
| Create packets | Build from descriptors |
| Validate access | Check capabilities |
| Order execution | Respect dependencies |
| Measure overhead | Track timing |

---

## Example: Full Packet Flow

### Input

```rust
#[system(reads = [Velocity], writes = [Position], phase = "simulation")]
fn physics(vel: View<Velocity>, mut pos: ViewMut<Position>) {
    for (v, p) in vel.iter().zip(pos.iter_mut()) {
        p.x += v.dx;
        p.y += v.dy;
    }
}
```

### Step 1: Descriptor

```rust
SystemDescriptor {
    id: SystemId::new(TypeId::of::<physics>(), "physics"),
    phase: Phase::Simulation,
    reads: vec![AccessDescriptor::read(TypeId::of::<Velocity>(), "Velocity")],
    writes: vec![AccessDescriptor::write(TypeId::of::<Position>(), "Position")],
    parallel: true,
    hot: true,
}
```

### Step 2: Registry

```rust
registry.register(physics_descriptor);
// Stored, validated, ready for scheduling
```

### Step 3: Schedule

```rust
let plan = SchedulePlan::build(&registry)?;
// physics is in Simulation phase
// May be batched with other non-conflicting systems
```

### Step 4: Packet

```rust
ExecutionPacket {
    system_id: SystemId::new(TypeId::of::<physics>(), "physics"),
    phase: Phase::Simulation,
    access_grants: vec![
        StorageBinding {
            data_type: TypeId::of::<Velocity>(),
            data_name: "Velocity",
            access: StorageAccess::Read,
        },
        StorageBinding {
            data_type: TypeId::of::<Position>(),
            data_name: "Position",
            access: StorageAccess::Write,
        },
    ],
    dependencies: vec![],  // No dependencies
    parallel_safe: true,
    batch_id: BatchId(0),
    system_fn: physics,
    hot: true,
}
```

### Step 5: Host Preparation

```rust
// Host adapter validates:
assert!(host.has_capability(HostCapabilities::READ_DATA));
assert!(host.has_capability(HostCapabilities::WRITE_DATA));
assert!(host.has_data(TypeId::of::<Velocity>()));
assert!(host.has_data(TypeId::of::<Position>()));
```

### Step 6: Dispatch

```rust
// Run in parallel batch
let ctx = ExecutionContext::new(access_grants);
physics(&ctx)?;
```

---

## Document Status

| Section | Completion |
|---------|------------|
| Core Concept | 100% |
| Packet Lifecycle | 100% |
| Packet Structure | 100% |
| Packet Creation | 100% |
| Packet Dispatch | 100% |
| Packet Properties | 100% |
| Packet vs Direct | 100% |
| Packet Metrics | 100% |
| Host Interaction | 100% |
| Example | 100% |

**Overall: 100%** — Execution Packet Model Canonical
