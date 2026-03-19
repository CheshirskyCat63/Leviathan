# ECR_05_HOT_PATH_ALLOCATION_GUARD

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Detect and bound allocations in hot execution sections.

---

## Non-Goal

- Does NOT replace allocator
- Does NOT carry heavy tracing in release hot path
- Does NOT live permanently in production as heavy monitor
- Does NOT prevent allocations (only detects)

---

## Scope

### In Scope

- Allocation counting
- Allocation tracking
- Threshold enforcement
- Diagnostic reporting
- CI budget checking

### Out of Scope

- Memory allocation
- Memory deallocation
- Garbage collection
- Memory pooling

---

## Runtime Position

```
System Execution → Allocation Guard → Allocator
```

Position: **Between hot systems and allocator**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Mark hot systems | Use hot flag from contract |
| Inject guards | Insert allocation tracking |
| Configure thresholds | Set budget limits |

---

## Runtime Role

| Role | Description |
|------|-------------|
| Track allocations | Count per-system allocations |
| Enforce budgets | Fail/warn on threshold exceed |
| Report diagnostics | Provide allocation telemetry |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| System execution | Call | Hot system invocation |
| Allocation events | Hook | Allocator callbacks |
| Thresholds | Config | Budget limits |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| Allocation count | Counter | Per-system count |
| Bytes allocated | Counter | Per-system bytes |
| Threshold violations | Event | Budget exceeded |
| Diagnostic report | Report | Allocation summary |

---

## Core Data Model

### Tracked Metrics

```
AllocationMetrics {
    allocation_count: usize,
    reallocation_count: usize,
    deallocation_count: usize,
    bytes_allocated: usize,
    bytes_freed: usize,
    peak_bytes: usize,
    temporary_buffers: usize,
    map_rebuilds: usize,
    string_creations: usize,
}
```

### Thresholds

```
AllocationThresholds {
    max_allocations_per_frame: usize,
    max_bytes_per_frame: usize,
    max_temporaries_per_frame: usize,
    max_map_rebuilds_per_frame: usize,
    max_string_creations_per_frame: usize,
}
```

### Guard Modes

| Mode | Behavior | Overhead |
|------|----------|----------|
| Off | No tracking | 0% |
| Counter | Count only | < 1% |
| Full | Detailed tracking | 5-20% |
| Strict | Fail on violation | Variable |

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | Allocator hooks |
| Does NOT touch | Allocation logic |
| Direction | Guard → Allocator |

**Boundary Rule:** Guard observes, does not control allocator.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| Hot system markers | Contract DSL | Which systems are hot |
| Threshold config | Config | Budget limits |
| Allocator hooks | Allocator | Allocation events |

---

## Performance Model

### Overhead by Mode

| Mode | CPU Overhead | Memory Overhead |
|------|--------------|-----------------|
| Off | 0% | 0 |
| Counter | < 1% | Per-thread counter |
| Full | 5-20% | Per-thread tracking |
| Strict | Variable | Per-thread tracking |

### Cost per Allocation

| Operation | Cost |
|-----------|------|
| Counter increment | < 10ns |
| Full tracking | < 100ns |
| Stack trace capture | 1-10μs |

**Principle:** In production, use Counter or Off. Full for profiling only.

---

## Safety Model

| Aspect | Impact |
|--------|--------|
| Memory safety | No direct impact |
| Thread safety | Per-thread counters |
| Performance safety | Critical - must be bounded |

**Safety Rule:** Guard itself must not allocate in hot path.

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Threshold exceeded | Runtime | Warn or fail |
| Guard allocation | Compile-time | Forbidden |
| Hook failure | Runtime | Disable guard |
| Counter overflow | Runtime | Saturate, warn |

---

## Forbidden Patterns

### Pattern 1: Full Tracing in Release Without Gate

```
FORBIDDEN:
#[cfg(not(debug_assertions))]
fn track_allocation() {
    capture_stack_trace();  // Heavy in release
}
```

**Reason:** Unexpected performance impact.

**Alternative:** Feature flag, explicit opt-in.

---

### Pattern 2: Hidden Instrumentation Allocations

```
FORBIDDEN:
fn track_allocation() {
    let report = Vec::new();  // Guard allocates!
    ...
}
```

**Reason:** Guard causes allocations it's trying to detect.

**Alternative:** Pre-allocated buffers, stack-only.

---

### Pattern 3: Using Guard as Heavy Runtime System

```
FORBIDDEN:
fn frame() {
    let guard = AllocationGuard::new();  // Heavy setup
    guard.enable_full_tracing();
    ...
}
```

**Reason:** Guard becomes overhead itself.

**Alternative:** Lightweight counters, pre-configured.

---

### Pattern 4: Synchronous I/O in Guard

```
FORBIDDEN:
fn on_threshold_exceeded() {
    write_to_file(report);  // Blocking I/O
}
```

**Reason:** I/O in hot path.

**Alternative:** Queue report, write later.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Per-system counters | Required | Count allocations |
| Thresholds | Required | Configurable limits |
| Debug fail/warning | Required | Alert on violation |
| CI budget check | Required | Regression detection |

### Deferred Features

| Feature | Reason |
|---------|--------|
| Stack trace capture | Heavy, optional |
| Allocation profiling | Complex, separate tool |
| Live visualization | UI concern |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Detailed allocation profiling | Separate profiling tool |
| Memory leak detection | Different scope |
| Custom allocator integration | Allocator layer |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Visible alloc-heavy systems | Allocations attributed |
| Spike correlation | Allocations match perf spikes |
| Budget enforced | CI fails on regression |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Allocations per hot system | Per-system count |
| Bytes per frame | Total allocation volume |
| Allocation regressions | Count of budget violations |
| Repeated command drift | Allocation variance across runs |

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

**Overall: 100%** — Hot Path Allocation Guard canonical
