# ECR_01_SYSTEM_CONTRACT_DSL

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Give each system/unit of execution a formal contract defining:
- reads
- writes
- phase
- ordering
- parallel eligibility
- determinism
- hotness
- domain

---

## Non-Goal

- Does NOT execute systems
- Does NOT build runtime graph by itself
- Does NOT replace storage API
- Does NOT own simulation truth

---

## Scope

### In Scope

- System contract definition
- Access specification
- Phase declaration
- Ordering constraints
- Parallel eligibility declaration
- Determinism marking
- Hot path marking
- Domain assignment

### Out of Scope

- System execution
- Schedule building
- Storage operations
- World access

---

## Runtime Position

```
Compile Time:
  Contract DSL → Validation → Metadata Generation

Runtime:
  Descriptors → Scheduler → Views
```

Position: **Pre-scheduling, pre-execution, contract definition layer**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Parse attributes | Extract contract from system definition |
| Validate fields | Ensure all required fields present |
| Generate metadata | Create SystemDescriptor, AccessDescriptor |
| Generate registry entries | Register system in contract registry |
| Type-check access | Verify read/write types match storage |

---

## Runtime Role

| Role | Description |
|------|-------------|
| Provide descriptors | Give scheduler formal system model |
| Enable validation | Allow access pattern checking |
| Support telemetry | Provide system metadata for metrics |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| System function | Rust fn | The system implementation |
| Contract attributes | Attributes | DSL-specified contract |
| Type metadata | Compile-time | Component/resource types |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| SystemDescriptor | Struct | Formal system description |
| AccessDescriptor | Struct | Read/write specification |
| SchedulingHints | Struct | Ordering and parallel hints |
| ViewDescriptor | Struct | View generation metadata |
| Telemetry metadata | Struct | System registration for metrics |

---

## Core Data Model

### SystemDescriptor

```
SystemDescriptor {
    id: SystemId,
    domain: Domain,
    phase: Phase,
    reads: Set<AccessPath>,
    writes: Set<AccessPath>,
    after: Set<SystemId>,
    before: Set<SystemId>,
    parallel: ParallelEligibility,
    deterministic: bool,
    hot: bool,
    main_thread_only: bool,
    debug_only: bool,
    validation_only: bool,
}
```

### Required Contract Fields

| Field | Type | Required | Description |
|-------|------|----------|-------------|
| `id` | SystemId | Yes | Unique system identifier |
| `domain` | Domain | Yes | Logical domain (physics, render, etc.) |
| `phase` | Phase | Yes | Execution phase |
| `reads` | Set<AccessPath> | Yes | Read access paths |
| `writes` | Set<AccessPath> | Yes | Write access paths |
| `after` | Set<SystemId> | No | Must run after these systems |
| `before` | Set<SystemId> | No | Must run before these systems |
| `parallel` | ParallelEligibility | Yes | Can run in parallel |
| `deterministic` | bool | Yes | Deterministic execution |
| `hot` | bool | Yes | Hot path (perf-critical) |
| `main_thread_only` | bool | No | Must run on main thread |
| `debug_only` | bool | No | Only in debug builds |
| `validation_only` | bool | No | Only for validation |

### AccessPath

```
AccessPath {
    target: AccessTarget,
    mode: AccessMode,
}

AccessTarget:
  | Component(type_id)
  | Resource(type_id)
  | Entity(entity_id)
  | Domain(domain_id)

AccessMode:
  | Read
  | Write
```

### ParallelEligibility

```
ParallelEligibility:
  | Never          // Must run alone
  | WithinPhase    // Can parallelize within phase
  | Always         // No restrictions
```

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Does NOT touch | Engine runtime, storage, world |
| Touches via | Descriptors, generated views |
| Direction | Contract → Scheduler → Engine |

**Boundary Rule:** Contract DSL is pure metadata. No runtime engine calls.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| Component registry | Storage layer | Component type info |
| Resource registry | Storage layer | Resource type info |
| Phase registry | Scheduler | Phase definitions |
| Domain registry | Architecture | Domain definitions |

---

## Performance Model

### Compile-Time

| Aspect | Cost |
|--------|------|
| Attribute parsing | Procedural macro overhead |
| Validation | Type checking |
| Code generation | Standard proc-macro cost |

### Runtime

| Aspect | Cost |
|--------|------|
| Descriptor access | Static reference |
| Metadata lookup | HashMap O(1) |
| Contract evaluation | None (pre-computed) |

**Principle:** All heavy lifting at compile-time. Runtime is static descriptors.

---

## Safety Model

| Aspect | Impact |
|--------|--------|
| Memory safety | No direct impact |
| Access safety | Enforced via views |
| Thread safety | Declared via parallel eligibility |

**Safety Rule:** Contract declares intent. View enforces access. Scheduler enforces parallelism.

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Missing required field | Compile-time | Compilation error |
| Invalid access path | Compile-time | Compilation error |
| Conflicting ordering | Compile-time | Compilation error |
| Duplicate system id | Compile-time | Compilation error |
| Unknown domain | Compile-time | Compilation error |

**All failures are compile-time. No runtime contract failures.**

---

## Forbidden Patterns

### Pattern 1: Hidden Reads/Writes

```
FORBIDDEN:
fn system(world: &mut World) {
    world.get::<Position>();  // Hidden read
}
```

**Reason:** Contract must declare all access.

**Alternative:** Declare read in contract.

---

### Pattern 2: Dynamic Contract Mutation

```
FORBIDDEN:
system.contract.reads.insert(new_access);  // Runtime mutation
```

**Reason:** Contracts are immutable after registration.

**Alternative:** Register new system with different contract.

---

### Pattern 3: Implicit Phase

```
FORBIDDEN:
fn system() { ... }  // No phase specified
```

**Reason:** Phase must be explicit.

**Alternative:** Declare phase in contract.

---

### Pattern 4: Implicit Parallel Eligibility

```
FORBIDDEN:
fn system() { ... }  // No parallel specified
```

**Reason:** Parallel eligibility must be explicit.

**Alternative:** Declare parallel in contract.

---

### Pattern 5: Stringly-Typed Domain in Hot Runtime

```
FORBIDDEN:
let domain = system.domain().as_str();  // Hot path
```

**Reason:** String comparison in hot path.

**Alternative:** Use domain id (enum/int).

---

### Pattern 6: Runtime Access Decision

```
FORBIDDEN:
fn system(world: &mut World) {
    if condition {
        world.get::<A>();
    } else {
        world.get::<B>();
    }
}
```

**Reason:** Access decided at runtime.

**Alternative:** Declare both in contract, use optionals.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| phase | Required | Execution phase |
| reads | Required | Read access paths |
| writes | Required | Write access paths |
| parallel | Required | Parallel eligibility |
| hot | Required | Hot path marking |
| deterministic | Required | Determinism marking |

### Deferred Features

| Feature | Priority | Reason |
|---------|----------|--------|
| main_thread_only | Optional | Specialized use case |
| debug_only | Optional | Debug infrastructure |
| validation_only | Optional | Validation infrastructure |
| Conditional access | Future | Complex access patterns |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Dynamic access patterns | Requires runtime evaluation |
| Conditional contracts | Complexity, rare use case |
| Contract inheritance | Not needed for MVP |
| Contract composition | Can be done manually |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Hot systems | No longer receive &mut World |
| Schedule building | Scheduler can build graph from contracts |
| Law checking | Illegal access patterns detected |
| Parallelization | Parallel batches enabled |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Systems covered | Number of systems with contracts |
| Hidden accesses eliminated | Count of undeclared access removed |
| Parallel batches enabled | Count of parallelizable batches |
| Contract coverage | % of systems with complete contracts |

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

**Overall: 100%** — System Contract DSL canonical
