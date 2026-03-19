# ECR_06_DATA_LAYOUT_POLICY

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Formalize how data is laid out, not "however it happens".

---

## Non-Goal

- Does NOT do automatic live migration in first version
- Does NOT build magical self-optimizing storage
- Does NOT mix policy and physical storage blindly
- Does NOT replace storage implementation

---

## Scope

### In Scope

- Layout policy definition
- Policy selection
- Policy enforcement
- Layout metadata
- Migration planning (future)

### Out of Scope

- Storage implementation
- Data allocation
- Data access
- Query execution

---

## Runtime Position

```
Component Metadata → Layout Policy → Storage Backend
```

Position: **Between component definition and storage implementation**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Declare policy | Component specifies preferred layout |
| Validate policy | Ensure policy is supported |
| Generate metadata | Layout descriptors |

---

## Runtime Role

| Role | Description |
|------|-------------|
| Select backend | Choose storage implementation |
| Enforce policy | Ensure layout matches declaration |
| Report status | Layout telemetry |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| Component metadata | Declaration | Preferred layout hints |
| Access patterns | Telemetry | Read/write characteristics |
| Performance data | Telemetry | Query performance |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| Layout descriptor | Metadata | Chosen layout |
| Storage backend | Implementation | Physical storage |
| Layout telemetry | Metrics | Layout statistics |

---

## Core Data Model

### Layout Policy Classes

| Policy | Description | Use Case |
|--------|-------------|----------|
| Dense | Contiguous, all entities | High-frequency access |
| Sparse | Indirect, present entities | Low-frequency access |
| Chunked | Fixed-size chunks | Cache-aligned iteration |
| SoA | Structure of Arrays | Multi-component queries |
| AoS | Array of Structures | Single-component access |
| Cache-grouped | Cache-line aligned | Hot data |
| Streaming-friendly | Sequential access | Streaming queries |
| Hot/cold split | Separate hot/cold data | Mixed access patterns |

### Policy Selection

```
select_policy(component, access_pattern) -> Policy:
    if access_pattern.frequency == High:
        if access_pattern.components > 1:
            return SoA
        else:
            return Dense
    
    if access_pattern.frequency == Low:
        return Sparse
    
    if access_pattern.sequential:
        return Streaming_Friendly
    
    if access_pattern.hot_cold_split:
        return Hot_Cold_Split
    
    return Dense  // Default
```

### Layout Descriptor

```
LayoutDescriptor {
    policy: Policy,
    element_size: usize,
    alignment: usize,
    chunk_size: Option<usize>,
    cache_line_size: usize,
    hot_fields: Option<Set<FieldId>>,
    cold_fields: Option<Set<FieldId>>,
}
```

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | Storage metadata, allocation hints |
| Does NOT touch | Storage data directly |
| Direction | Policy → Storage backend |

**Boundary Rule:** Policy declares intent, storage implements.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| Component size | Codegen | Size in bytes |
| Access frequency | Telemetry | Hot/cold classification |
| Query patterns | Telemetry | Multi-component queries |
| Cache characteristics | Platform | Cache line size, etc. |

---

## Performance Model

### Layout Impact

| Layout | Cache Behavior | Iteration Speed |
|--------|----------------|-----------------|
| Dense | Excellent | Fast |
| Sparse | Poor | Slow (indirect) |
| Chunked | Excellent | Fast (aligned) |
| SoA | Excellent | Very fast (multi) |
| AoS | Good | Fast (single) |

### Potential Gains

| Change | Potential Gain |
|--------|----------------|
| Sparse → Dense | 2-5x |
| AoS → SoA | 2-5x (multi-component) |
| Random → Chunked | 1.5-3x |

---

## Safety Model

| Aspect | Impact |
|--------|--------|
| Memory safety | No direct impact |
| Thread safety | No direct impact |
| Correctness | Critical - must match reality |

**Safety Rule:** Declared layout must match actual layout.

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Policy not supported | Compile-time | Error |
| Layout mismatch | Runtime | Warn, continue |
| Migration failure | Runtime | Abort migration |

---

## Forbidden Patterns

### Pattern 1: Silent Policy Fallback Without Visibility

```
FORBIDDEN:
fn get_storage(policy) -> Storage {
    if policy == SoA && !soa_supported {
        return AoS;  // Silent fallback
    }
}
```

**Reason:** Hidden behavior, performance surprise.

**Alternative:** Explicit fallback with warning.

---

### Pattern 2: Dynamic Layout Switching in First Implementation

```
FORBIDDEN:
fn optimize_layout() {
    if performance_bad {
        switch_layout(SoA);  // Live migration
    }
}
```

**Reason:** Complex, risky, not needed for MVP.

**Alternative:** Static layout, manual migration.

---

### Pattern 3: Layout Declared But Ignored

```
FORBIDDEN:
#[layout(SoA)]
struct Position { ... }

// Storage uses AoS anyway
```

**Reason:** Declaration is lie.

**Alternative:** Error if unsupported, or honor declaration.

---

### Pattern 4: Multiple Hidden Storage Forms for Same Truth

```
FORBIDDEN:
// Position stored as:
// - SoA in storage_v1
// - AoS in storage_v2
// - Chunked in cache
```

**Reason:** Confusing, hard to reason about.

**Alternative:** One canonical storage per component.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Manual policy selection | Required | Explicit layout choice |
| Explicit SoA/AoS support | Required | Both layouts available |
| Chunk storage | Required | Where justified |
| No auto migration | Required | Manual only |

### Deferred Features

| Feature | Reason |
|---------|--------|
| Auto policy selection | Needs telemetry data |
| Live migration | Complex, risky |
| Hybrid layouts | Complexity |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Automatic layout optimization | Needs production data |
| Layout migration tooling | Future work |
| Layout profiling | Separate tool |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Visible layout | Per-component layout documented |
| Measurable gains | Iteration throughput improved |
| No ambiguity | One layout per component |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Iteration throughput | Per-layout performance |
| Cache-sensitive benchmarks | Cache behavior |
| Memory footprint | Per-policy memory usage |
| Hot query speed | Query performance delta |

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

**Overall: 100%** — Data Layout Policy canonical
