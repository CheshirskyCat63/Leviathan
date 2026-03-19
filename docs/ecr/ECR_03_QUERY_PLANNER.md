# ECR_03_QUERY_PLANNER

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Select efficient query execution path based on data characteristics, not generic traversal.

---

## Non-Goal

- Does NOT become heavy runtime optimizer
- Does NOT continuously rebuild everything
- Does NOT become self-modifying planner
- Does NOT replace storage layer

---

## Scope

### In Scope

- Query path selection
- Heuristic-based decisions
- Telemetry-backed choices
- Static hint integration
- Path visibility

### Out of Scope

- Storage implementation
- Query execution
- Data migration
- Live optimization

---

## Runtime Position

```
View → Query Planner → Storage Execution
```

Position: **Between view layer and storage kernel**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Use static hints | Component/layout metadata |
| Validate hints | Ensure hints match reality |
| Generate path options | Pre-compute candidate paths |

---

## Runtime Role

| Role | Description |
|------|-------------|
| Select path | Choose execution path per query |
| Bounded decision | Fast heuristic evaluation |
| Report choice | Telemetry visibility |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| Query descriptor | Metadata | Query specification |
| Data characteristics | Runtime | Density, sparsity, cardinality |
| Layout hints | Compile-time | SoA/AoS, chunk suitability |
| Telemetry | Runtime | Past query performance |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| Execution path | Enum | Selected query path |
| Path parameters | Struct | Path-specific config |
| Telemetry data | Metrics | Path choice, rationale |

---

## Core Data Model

### Data Characteristics

```
DataCharacteristics {
    density: f32,           // 0.0 - 1.0, fraction of entities with component
    sparsity: f32,          // 1.0 - density
    filter_cardinality: usize,  // Expected result count
    hotness: bool,          // Hot path query
    chunk_suitable: bool,   // Can use chunk iteration
    soa_available: bool,    // SoA layout available
    aos_available: bool,    // AoS layout available
    batch_partition: bool,  // Can partition across threads
}
```

### Execution Paths

| Path | Use Case | Characteristics |
|------|----------|-----------------|
| Dense scan | High density (> 0.7) | Linear, cache-friendly |
| Sparse scan | Low density (< 0.3) | Skip-heavy, indirect |
| Filtered dense | Medium density + filter | Dense + condition |
| Chunk iteration | Chunked storage | Cache-aligned chunks |
| SoA zip | Multi-component SoA | Tight iteration |
| Partitioned batch | Parallel-eligible | Thread-distributed |

### Path Selection

```
select_path(query, characteristics):
    if characteristics.density > 0.7:
        if characteristics.soa_available:
            return SoA_Zip_Iteration
        else:
            return Dense_Scan
    
    if characteristics.density < 0.3:
        return Sparse_Scan
    
    if characteristics.chunk_suitable:
        return Chunk_Iteration
    
    if characteristics.filter_cardinality < 100:
        return Filtered_Dense
    
    if characteristics.batch_partition:
        return Partitioned_Batch
    
    return Dense_Scan  // Default fallback
```

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | Storage metadata, query descriptors |
| Does NOT touch | Storage data directly |
| Direction | Planner → Storage kernel |

**Boundary Rule:** Planner decides path, storage executes. No direct data access by planner.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| Component density | Storage | Per-component density stats |
| Layout info | Storage | SoA/AoS/chunk availability |
| Query history | Telemetry | Past query performance |
| Static hints | Codegen | Compile-time hints |

---

## Performance Model

### Decision Cost

| Aspect | Cost |
|--------|------|
| Path selection | < 100ns |
| Heuristic evaluation | < 1μs |
| Telemetry lookup | < 100ns |

### Query Speedup Potential

| Path Change | Potential Gain |
|-------------|----------------|
| Dense → SoA | 2-5x |
| Sparse → Chunked | 1.5-3x |
| Generic → Specialized | 2-10x |

**Principle:** Planner overhead is negligible compared to query speedup.

---

## Safety Model

| Aspect | Impact |
|--------|--------|
| Memory safety | No direct impact |
| Thread safety | No direct impact |
| Predictability | Critical - must be deterministic |

**Safety Rule:** Planner decisions must be reproducible in deterministic mode.

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| No valid path | Runtime | Fallback to dense scan |
| Telemetry unavailable | Runtime | Use heuristics only |
| Characteristics unknown | Runtime | Conservative defaults |
| Path slower than expected | Telemetry | Log, continue |

---

## Forbidden Patterns

### Pattern 1: Live Planner with Unbounded Adaptive Complexity

```
FORBIDDEN:
fn select_path(query) {
    for _ in 0..1000 {  // Unbounded loop
        try_optimize();
    }
}
```

**Reason:** Unpredictable, unbounded.

**Alternative:** Fixed iteration count, bounded heuristics.

---

### Pattern 2: Full Runtime Introspection Every Frame

```
FORBIDDEN:
fn select_path(query) {
    let stats = analyze_all_storage();  // Expensive
    ...
}
```

**Reason:** Too expensive for hot path.

**Alternative:** Cached stats, periodic update.

---

### Pattern 3: Planner Allocations in Hot Path

```
FORBIDDEN:
fn select_path(query) -> Path {
    let mut options = Vec::new();  // Heap allocation
    ...
}
```

**Reason:** Allocation in hot path.

**Alternative:** Pre-allocated buffers, stack-only.

---

### Pattern 4: Planner Decisions Without Telemetry Visibility

```
FORBIDDEN:
fn select_path(query) -> Path {
    return guess_path();  // No logging
}
```

**Reason:** Invisible decisions.

**Alternative:** Log every decision with rationale.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Dense vs sparse | Required | Density-based selection |
| One heuristic | Required | Simple density threshold |
| Path telemetry | Required | Log chosen path |
| Manual review | Required | Human can verify choices |

### Deferred Features

| Feature | Reason |
|---------|--------|
| Adaptive optimization | Complexity |
| Machine learning paths | Overkill |
| Multi-level planning | Not needed yet |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Adaptive planner | Needs telemetry data first |
| ML-based selection | Requires training data |
| Query plan caching | Lifetime complexity |
| Cross-query optimization | Complexity |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Measurable speedup | Fat queries faster |
| Predictable choice | Same query = same path |
| No planner spikes | Overhead < 1μs |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Query time by path | Per-path performance |
| Path selection frequency | Which paths used |
| Planner overhead | Decision time |
| Cache locality delta | Improvement from path selection |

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

**Overall: 100%** — Query Planner canonical
