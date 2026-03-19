# ECR_02_WORLD_ACCESS_VIEWS

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Replace raw &mut World with narrow, typed views that enforce contract-declared access.

---

## Non-Goal

- Does NOT store world
- Does NOT create second truth
- Does NOT implement ECS itself
- Does NOT own simulation state

---

## Scope

### In Scope

- View type generation
- Access enforcement
- Domain-scoped views
- Execution-safe handles
- Borrow discipline

### Out of Scope

- World storage
- Component implementation
- Resource implementation
- Query execution

---

## Runtime Position

```
Contract DSL → View Descriptor → View Generation → System Execution
```

Position: **Between contract layer and system execution**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Generate view types | Create typed view from contract |
| Type-check access | Verify view matches contract |
| Generate wrappers | Create borrow-safe accessors |

---

## Runtime Role

| Role | Description |
|------|-------------|
| Construct views | Build view from world + descriptor |
| Enforce access | Ensure only declared access allowed |
| Provide context | Give system narrow execution context |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| World | Engine | Source of truth |
| SystemDescriptor | Contract | Access specification |
| ViewDescriptor | Generated | View type metadata |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| View | Struct | Narrow access handle |
| Query results | Iterator | Filtered entity access |
| Resources | Reference | Declared resource access |

---

## Core Data Model

### View Types

```
View {
    read_storages: Set<ReadStorage>,
    write_storages: Set<WriteStorage>,
    read_resources: Set<ReadResource>,
    write_resources: Set<WriteResource>,
    domain_helpers: Set<Helper>,
    execution_handles: Set<Handle>,
}
```

### Example Views

| View | Domain | Access |
|------|--------|--------|
| PhysicsView | physics | Position (RW), Velocity (RW), Mass (R) |
| FireView | fire | Burning (RW), Heat (R), Spread (W) |
| StreamingView | streaming | Loaded (R), Pending (RW), Priority (R) |
| RenderExtractView | render | Transform (R), Mesh (R), Material (R) |
| CollisionStepView | collision | Collider (RW), Contacts (W), Spatial (R) |

### View Composition

```
PhysicsView {
    // Read storages
    mass: ReadStorage<Mass>,
    
    // Write storages
    position: WriteStorage<Position>,
    velocity: WriteStorage<Velocity>,
    
    // Read resources
    physics_config: ReadResource<PhysicsConfig>,
    gravity: ReadResource<Gravity>,
    
    // Write resources
    physics_state: WriteResource<PhysicsState>,
    
    // Domain helpers
    integrate: PhysicsIntegrateHelper,
    collide: CollisionHelper,
}
```

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | World, storage, resources |
| Direction | View → Storage → Engine |
| Penetration | Controlled, type-safe |

**Boundary Rule:** View is the ONLY legal way for systems to touch world internals.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| Component registry | Storage | Component type info |
| Resource registry | Storage | Resource type info |
| View descriptors | Codegen | View type metadata |
| Domain definitions | Architecture | Domain boundaries |

---

## Performance Model

### Construction Cost

| Aspect | Cost |
|--------|------|
| View creation | Stack allocation |
| Storage lookup | O(1) pointer copy |
| No heap allocation | By design |

### Access Cost

| Aspect | Cost |
|--------|------|
| Component access | Direct pointer |
| Resource access | Direct pointer |
| Query iteration | Same as raw storage |

**Principle:** Views are zero-cost abstractions over raw access.

---

## Safety Model

### Borrow Discipline

| Rule | Enforcement |
|------|-------------|
| Disjoint writes | View type system |
| No aliasing | Rust borrow checker |
| Scope-bound | View lifetime = system lifetime |

### Access Enforcement

```
Contract declares: reads Position, writes Velocity

View provides:
  - position: ReadStorage<Position>
  - velocity: WriteStorage<Velocity>
  
Access to other components: COMPILE ERROR
```

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Borrow conflict | Runtime | Panic (should not happen with contracts) |
| Invalid access | Compile-time | Compilation error |
| View outlives scope | Compile-time | Lifetime error |
| Missing component | Runtime | Option/Result |

---

## Forbidden Patterns

### Pattern 1: Fallback to Full World Access

```
FORBIDDEN:
fn system(view: PhysicsView, world: &mut World) {
    world.get::<OtherComponent>();  // Bypass view
}
```

**Reason:** Violates contract boundary.

**Alternative:** Declare in contract or use different view.

---

### Pattern 2: Optional Hidden Escape Hatch

```
FORBIDDEN:
impl View {
    fn unsafe_world(&self) -> &mut World { ... }  // Escape hatch
}
```

**Reason:** Defeats entire purpose of views.

**Alternative:** No escape hatch. Ever.

---

### Pattern 3: Runtime Reflection-Based Field Lookup

```
FORBIDDEN:
let component = view.get_by_name("Position");  // String lookup
```

**Reason:** String comparison, no type safety.

**Alternative:** Use typed accessors.

---

### Pattern 4: Storing View Beyond Execution Scope

```
FORBIDDEN:
static CACHED_VIEW: Option<PhysicsView> = None;  // View stored globally
```

**Reason:** View lifetime = system execution.

**Alternative:** Re-create view each execution.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Component access | Required | Read/write storage |
| Generated wrappers | Required | Type-safe accessors |
| Domain views | Required | Domain-scoped access |
| Borrow enforcement | Required | Rust borrow checker |

### Target Systems

| System | View | Status |
|--------|------|--------|
| Physics integrate | PhysicsView | Migrate |
| Fire spread | FireView | Migrate |
| Streaming load | StreamingView | Migrate |

---

## Deferred Work

| Work | Reason |
|------|--------|
| View composition | Can be done manually |
| View inheritance | Not needed |
| Dynamic views | Unsafe, complex |
| View caching | Lifetime issues |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| No direct world write | Migrated systems use views only |
| Same behavior | Baseline parity |
| Clear boundaries | Access visible in code review |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Systems migrated | Count of systems off &mut World |
| Borrow complexity | Reduction in conflict complexity |
| Parallel-safe views | Count of parallelizable views |
| Access violations | Count of detected violations |

---

## Document Status

| Section | Completion |
|---------|------------|
| Purpose | 100% |
| Non-Goal | 100% |
| Scope | 100% |
| Runtime Position | 100% |
| Compile-Time Role | 100% |
| Runtime Role | 100% |
| Inputs/Outputs | 100% |
| Core Data Model | 100% |
| Engine Penetration Boundary | 100% |
| Required Metadata | 100% |
| Performance Model | 100% |
| Safety Model | 100% |
| Failure Modes | 100% |
| Forbidden Patterns | 100% |
| MVP | 100% |
| Deferred Work | 100% |
| Success Criteria | 100% |
| Metrics | 100% |

**Overall: 100%** — World Access Views canonical
