# ECR_04_PARALLEL_SCHEDULE_BUILDER

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Automatically build execution graph and parallel-ready batches from system contracts.

---

## Non-Goal

- Does NOT become full adaptive runtime AI
- Does NOT hide execution order
- Does NOT rebuild graph every frame without reason
- Does NOT replace manual orchestration entirely

---

## Scope

### In Scope

- Dependency graph construction
- Conflict detection
- Batch grouping
- Worker assignment
- Barrier insertion
- Deterministic scheduling

### Out of Scope

- System execution
- Worker management
- Load balancing (worker layer)
- Dynamic rescheduling

---

## Runtime Position

```
Contract DSL → Schedule Builder → Worker Pool → Execution
```

Position: **Between contracts and execution**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Prepare metadata | Registration maps |
| Validate ordering | Detect cycles at compile-time |
| Pre-compute hints | Batch size hints |

---

## Runtime Role

| Role | Description |
|------|-------------|
| Build schedule | Create execution graph |
| Detect conflicts | Find read/write conflicts |
| Group batches | Create parallel batches |
| Insert barriers | Synchronization points |
| Execute schedule | Dispatch to workers |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| System descriptors | Contract | All system contracts |
| Read/write sets | Contract | Access specifications |
| Explicit ordering | Contract | before/after constraints |
| Phase order | Config | Phase execution order |
| Thread constraints | Contract | main_thread_only flags |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| Phase DAG | Graph | Phase dependencies |
| Intra-phase deps | Graph | System dependencies within phase |
| Conflict barriers | Set | Synchronization points |
| Batch groups | Set<Set> | Parallelizable system groups |
| Execution schedule | Schedule | Final dispatch order |

---

## Core Data Model

### Dependency Graph

```
DependencyGraph {
    nodes: Map<SystemId, SystemNode>,
    edges: Set<Edge>,
    phases: Map<Phase, Set<SystemId>>,
}

SystemNode {
    id: SystemId,
    phase: Phase,
    reads: Set<AccessPath>,
    writes: Set<AccessPath>,
    constraints: Constraints,
}

Edge {
    from: SystemId,
    to: SystemId,
    reason: EdgeReason,
}

EdgeReason:
  | ExplicitOrdering      // before/after declared
  | WriteAfterWrite       // Same component, both write
  | WriteAfterRead        // Write after read conflict
  | ReadAfterWrite        // Read after write conflict
  | SameMainThread        // Both main_thread_only
```

### Batch Model

```
Batch {
    systems: Set<SystemId>,
    parallel: bool,
    worker_hint: Option<WorkerId>,
}

Schedule {
    phases: Vec<PhaseSchedule>,
}

PhaseSchedule {
    phase: Phase,
    batches: Vec<Batch>,
    barriers: Vec<Barrier>,
}

Barrier {
    after: Set<SystemId>,
    before: Set<SystemId>,
    reason: BarrierReason,
}
```

### Conflict Detection

```
conflicts(a: System, b: System) -> bool {
    // Write-Write conflict
    if a.writes ∩ b.writes ≠ ∅:
        return true
    
    // Write-Read conflict
    if a.writes ∩ b.reads ≠ ∅:
        return true
    
    if b.writes ∩ a.reads ≠ ∅:
        return true
    
    // Main thread constraint
    if a.main_thread_only && b.main_thread_only:
        return true
    
    return false
}
```

### Schedule Building Algorithm

```
build_schedule(systems: Set<System>) -> Schedule:
    // 1. Group by phase
    phases = group_by_phase(systems)
    
    // 2. Build dependency graph per phase
    for phase in phases:
        graph = build_dependency_graph(phase.systems)
        
        // 3. Detect cycles
        if has_cycle(graph):
            error("Cyclic dependency in phase", phase)
        
        // 4. Topological sort
        order = topological_sort(graph)
        
        // 5. Batch grouping
        batches = group_batches(order, graph)
        
        // 6. Insert barriers
        batches = insert_barriers(batches, graph)
        
        phase.schedule = batches
    
    return Schedule(phases)

group_batches(order, graph) -> Vec<Batch>:
    batches = []
    current_batch = []
    
    for system in order:
        if can_add_to_batch(system, current_batch, graph):
            current_batch.add(system)
        else:
            if current_batch not empty:
                batches.add(Batch(current_batch, parallel=true))
            current_batch = [system]
    
    if current_batch not empty:
        batches.add(Batch(current_batch, parallel=true))
    
    return batches
```

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | Worker pool, execution queue |
| Does NOT touch | World, storage directly |
| Direction | Scheduler → Workers → Systems |

**Boundary Rule:** Scheduler dispatches, does not execute.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| System descriptors | Contract DSL | All system contracts |
| Phase definitions | Config | Phase order and boundaries |
| Worker count | Config | Available parallelism |
| Thread affinity | Config | Worker thread hints |

---

## Performance Model

### Schedule Building Cost

| Aspect | Cost |
|--------|------|
| Graph construction | O(N²) worst case |
| Topological sort | O(N + E) |
| Batch grouping | O(N) |
| Total (once) | O(N²) |

**Note:** Schedule built once, executed every frame. Build cost amortized.

### Execution Speedup

| Scenario | Potential Gain |
|----------|----------------|
| Serial → Parallel | 2-4x (depending on core count) |
| Conflict-heavy → Optimized | 1.5-2x |
| Manual → Automatic | Same or better |

---

## Safety Model

| Aspect | Impact |
|--------|--------|
| Data races | Prevented by conflict detection |
| Deadlocks | Prevented by DAG structure |
| Starvation | Prevented by fair scheduling |

**Safety Rule:** If scheduler says parallel, it's safe. If conflict, sequential.

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Cyclic dependency | Build-time | Error, refuse to build |
| Unresolvable conflict | Build-time | Force sequential |
| Worker unavailable | Runtime | Fallback to main thread |
| Schedule too large | Runtime | Warn, continue |

---

## Forbidden Patterns

### Pattern 1: Hidden Runtime Reorder

```
FORBIDDEN:
fn execute(schedule) {
    if performance_mode {
        reorder_for_speed();  // Hidden reorder
    }
}
```

**Reason:** Violates determinism, hides behavior.

**Alternative:** Reorder must be explicit in schedule.

---

### Pattern 2: Scheduling Based on Opaque Heuristics

```
FORBIDDEN:
fn should_parallelize(a, b) {
    return ml_model.predict(a, b);  // Black box
}
```

**Reason:** Unpredictable, unexplainable.

**Alternative:** Explicit rules, documented heuristics.

---

### Pattern 3: Dynamic Graph Rebuild Every Frame

```
FORBIDDEN:
fn frame() {
    schedule = build_schedule();  // Every frame
    execute(schedule);
}
```

**Reason:** Wasteful, unpredictable.

**Alternative:** Build once, rebuild on demand.

---

### Pattern 4: Schedule That Ignores Deterministic Mode

```
FORBIDDEN:
fn build_schedule(mode) {
    if mode == Deterministic {
        // Still uses non-deterministic batch order
    }
}
```

**Reason:** Violates determinism guarantee.

**Alternative:** Deterministic mode forces stable order.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Fixed phases | Required | Phase-based execution |
| Conflict edge insertion | Required | Detect conflicts |
| Topological sort | Required | Order systems |
| Batch grouping | Required | Group parallelizable systems |
| Worker pool execution | Required | Dispatch to workers |

### Deferred Features

| Feature | Reason |
|---------|--------|
| Dynamic load balancing | Worker layer responsibility |
| Adaptive batch sizing | Needs telemetry first |
| Cross-frame scheduling | Complexity |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Live schedule adaptation | Complexity, risk |
| Worker stealing | Worker layer |
| Priority scheduling | Not needed yet |
| Conditional scheduling | Rare use case |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Measurable speedup | Faster than sequential baseline |
| Stable deterministic mode | Reproducible execution |
| No invalid parallel access | Zero data races |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Batch count | Number of parallel batches |
| Worker occupancy | Thread utilization |
| Frame time delta | Speedup measurement |
| Conflict count | Detected conflicts |
| Barrier count | Synchronization points |
| Deterministic replay | Consistency check |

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

**Overall: 100%** — Parallel Schedule Builder canonical
