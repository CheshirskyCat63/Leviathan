# ECR_07_DETERMINISTIC_EXECUTION_MODE

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Provide reproducible execution for debugging, testing, and regression detection.

---

## Non-Goal

- Does NOT make entire runtime always deterministic in release
- Does NOT prohibit optimization where determinism mode is off
- Does NOT replace correctness tests
- Does NOT guarantee cross-platform determinism

---

## Scope

### In Scope

- Execution order fixation
- Batch order fixation
- Entity iteration order
- RNG control
- Event order
- Stable sorting

### Out of Scope

- Floating-point determinism (platform-dependent)
- Cross-platform determinism
- Network determinism
- Save/load determinism

---

## Runtime Position

```
Schedule → Determinism Gate → Execution
```

Position: **Between scheduling and execution**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Tag sensitive systems | Mark determinism-dependent |
| Validate dependencies | Ensure no non-deterministic deps |
| Generate stable paths | Ensure stable code generation |

---

## Runtime Role

| Role | Description |
|------|-------------|
| Fix execution order | Enforce stable schedule |
| Fix iteration order | Stable entity traversal |
| Control RNG | Seeded random |
| Validate determinism | Check for divergence |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| Schedule | Graph | Execution schedule |
| RNG seed | Integer | Random seed |
| Determinism flag | Config | Mode on/off |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| Stable schedule | Schedule | Deterministic order |
| RNG state | State | Seeded generator |
| Validation report | Report | Divergence detection |

---

## Core Data Model

### Deterministic Guarantees

| Aspect | Guarantee |
|--------|-----------|
| Execution order | Topological schedule order |
| Batch order | Stable sort by system id |
| Entity iteration | Stable ID order |
| RNG | Seeded, reproducible |
| Event order | Timestamp + priority |
| Sorting | Stable algorithms only |

### Determinism Mode

```
DeterminismMode:
  | Off          // Normal execution
  | Record       // Record execution for replay
  | Replay       // Replay recorded execution
  | Validate     // Compare against recording
```

### RNG Control

```
DeterministicRNG {
    seed: u64,
    state: RNGState,
    calls: usize,  // Call count for validation
}

fn next(&mut self) -> u64 {
    self.calls += 1;
    self.state.next()
}
```

### Entity Iteration Order

```
// Deterministic iteration
for entity in entities.sorted_by_id() {
    // Guaranteed order
}

// Non-deterministic (forbidden in determinism mode)
for entity in entities.iter() {
    // Unspecified order
}
```

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | Scheduler, storage iteration, RNG |
| Does NOT touch | World data |
| Direction | Gate → Scheduler → Storage |

**Boundary Rule:** Gate controls order, does not touch data.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| System order | Schedule | Execution order |
| Entity IDs | Storage | Stable identifiers |
| RNG seed | Config | Random seed |
| Recording | File | Previous execution |

---

## Performance Model

### Overhead

| Mode | Overhead | Reason |
|------|----------|--------|
| Off | 0% | No determinism checks |
| Record | 5-10% | Recording overhead |
| Replay | 0-5% | Validation overhead |
| Validate | 10-15% | Comparison overhead |

### Acceptable Cost

| Environment | Acceptable Overhead |
|-------------|---------------------|
| Release | 0% (off) |
| Debug | 5-15% |
| CI | Acceptable |
| Profiling | Acceptable |

---

## Safety Model

| Aspect | Impact |
|--------|--------|
| Memory safety | No direct impact |
| Thread safety | No direct impact |
| Correctness | Critical - enables bug reproduction |

**Safety Rule:** Deterministic mode must be truly deterministic, or fail explicitly.

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Divergence detected | Runtime | Report, continue or fail |
| RNG mismatch | Runtime | Report, fail |
| Order violation | Runtime | Report, fail |
| Recording unavailable | Runtime | Disable replay, warn |

---

## Forbidden Patterns

### Pattern 1: Claiming Deterministic While Allowing Unstable Iteration

```
FORBIDDEN:
fn deterministic_system(entities) {
    for e in entities.iter() {  // Unstable order
        ...
    }
}
```

**Reason:** Violates determinism guarantee.

**Alternative:** Use stable iteration.

---

### Pattern 2: Hidden RNG Sources

```
FORBIDDEN:
fn system() {
    let random = rand::random();  // Uncontrolled RNG
}
```

**Reason:** Breaks determinism.

**Alternative:** Use deterministic RNG from context.

---

### Pattern 3: Thread Scheduling Affecting Semantics

```
FORBIDDEN:
fn parallel_system() {
    // Result depends on which thread runs first
    if thread_id() == 0 {
        a();
    } else {
        b();
    }
}
```

**Reason:** Non-deterministic outcome.

**Alternative:** Remove thread dependency, or force order.

---

### Pattern 4: Unstable Sorting

```
FORBIDDEN:
fn sort_entities(entities) {
    entities.sort_by(|a, b| ...);  // Unstable
}
```

**Reason:** Order not guaranteed.

**Alternative:** Use stable sort.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Stable schedule | Required | Deterministic execution order |
| Stable entity order | Required | Deterministic iteration |
| Controlled RNG | Required | Seeded random |
| Deterministic diff | Required | Divergence detection |

### Deferred Features

| Feature | Reason |
|---------|--------|
| Cross-platform determinism | Hard, rare need |
| Network determinism | Different scope |
| Floating-point determinism | Platform-dependent |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Full replay system | Complex, separate tool |
| Snapshot comparison | Future work |
| Deterministic floating-point | Requires soft float |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Same seed + same input = same output | Reproducible |
| Divergence report | Detectable |
| Regression tests reliable | Flaky tests eliminated |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Divergence rate | Count of divergences |
| Replay consistency | Success rate |
| Deterministic overhead | Performance cost |
| Bug reproduction success | Reproducible bugs |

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

**Overall: 100%** — Deterministic Execution Mode canonical
