# ECR_08_ENGINE_TELEMETRY_SPINE

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Make runtime behavior observable as part of architecture, not as afterthought.

---

## Non-Goal

- Does NOT be heavy always-on tracing framework
- Does NOT replace external profilers
- Does NOT carry gigantic analytics backend
- Does NOT become control plane

---

## Scope

### In Scope

- Timing collection
- Allocation counting
- Parallelism metrics
- Storage metrics
- Query metrics
- Spike attribution

### Out of Scope

- External profiling
- Analytics pipeline
- Visualization UI
- Control decisions

---

## Runtime Position

```
All Subsystems → Telemetry Spine → Export
```

Position: **Cross-cutting observability layer**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Auto-insert hooks | Macro-based instrumentation |
| Configure collection | Feature flags for metrics |
| Generate metadata | Telemetry descriptors |

---

## Runtime Role

| Role | Description |
|------|-------------|
| Collect metrics | Gather timing, counts, etc. |
| Buffer data | Ring buffers, bounded storage |
| Export data | Output to file/network/console |
| Attribute spikes | Identify bottlenecks |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| System execution | Events | Timing, results |
| Allocation events | Events | Memory operations |
| Worker state | Events | Thread activity |
| Storage operations | Events | Query, scan counts |
| Scheduler events | Events | Batch, barrier info |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| Timing reports | Metrics | Per-system, per-phase |
| Allocation reports | Metrics | Per-system, per-frame |
| Parallelism reports | Metrics | Worker occupancy |
| Spike attribution | Report | Bottleneck identification |
| Export files | Data | JSON/binary dumps |

---

## Core Data Model

### Metric Categories

| Category | Metrics |
|----------|---------|
| Timing | System time, batch time, frame time |
| Memory | Allocation count, bytes, peaks |
| Parallelism | Worker occupancy, queue depth, contention |
| Storage | Scan count, hit rate, layout efficiency |
| Scheduling | Batch count, barrier count, conflicts |

### Telemetry Buffer

```
TelemetryBuffer {
    timing: RingBuffer<TimingEvent>,
    allocations: RingBuffer<AllocationEvent>,
    workers: RingBuffer<WorkerEvent>,
    storage: RingBuffer<StorageEvent>,
    scheduling: RingBuffer<ScheduleEvent>,
}
```

### Event Types

```
TimingEvent {
    system_id: SystemId,
    start_time: Instant,
    duration: Duration,
    phase: Phase,
}

AllocationEvent {
    system_id: SystemId,
    count: usize,
    bytes: usize,
}

WorkerEvent {
    worker_id: WorkerId,
    state: WorkerState,
    timestamp: Instant,
}

StorageEvent {
    query_id: QueryId,
    path: QueryPath,
    entities_scanned: usize,
    duration: Duration,
}

ScheduleEvent {
    batch_id: BatchId,
    systems: Set<SystemId>,
    parallel: bool,
}
```

### Spike Attribution

```
SpikeReport {
    frame: FrameId,
    spike_duration: Duration,
    attribution: Vec<Attribution>,
}

Attribution {
    system_id: SystemId,
    contribution_percent: f32,
    category: Category,  // Timing, Allocation, Contention
}
```

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | Scheduler, allocator, storage, workers |
| Does NOT touch | World data |
| Direction | All subsystems → Spine → Export |

**Boundary Rule:** Spine observes, does not control.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| System registry | Contract DSL | System descriptors |
| Phase registry | Scheduler | Phase definitions |
| Worker config | Scheduler | Worker count, affinity |
| Export config | Config | Output format, destination |

---

## Performance Model

### Overhead by Mode

| Mode | Overhead | Use Case |
|------|----------|----------|
| Off | 0% | Production default |
| Counters | < 1% | Production monitoring |
| Timing | 1-5% | Debug profiling |
| Full | 5-20% | Deep profiling |

### Buffer Cost

| Buffer | Size | Allocation |
|--------|------|------------|
| Timing | 10K events | Pre-allocated |
| Allocations | 10K events | Pre-allocated |
| Workers | 1K events | Pre-allocated |
| Storage | 10K events | Pre-allocated |

**Principle:** No telemetry allocations in hot path.

---

## Safety Model

| Aspect | Impact |
|--------|--------|
| Memory safety | No direct impact |
| Thread safety | Per-thread buffers |
| Performance safety | Must be bounded |

**Safety Rule:** Telemetry must not cause performance degradation by itself.

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Buffer full | Runtime | Wrap, drop oldest |
| Export failed | Runtime | Log, continue |
| Hook error | Runtime | Disable hook, warn |
| Allocation in telemetry | Compile-time | Forbidden |

---

## Forbidden Patterns

### Pattern 1: Telemetry That Allocates Heavily in Hot Path

```
FORBIDDEN:
fn record_timing(event) {
    let buffer = Vec::new();  // Allocation!
    buffer.push(event);
}
```

**Reason:** Telemetry causes allocations.

**Alternative:** Pre-allocated ring buffer.

---

### Pattern 2: Synchronous I/O in Hot Runtime

```
FORBIDDEN:
fn record_event(event) {
    file.write(event);  // Blocking I/O!
}
```

**Reason:** Blocks hot path.

**Alternative:** Buffer, write later.

---

### Pattern 3: Infinite Log Retention

```
FORBIDDEN:
static EVENTS: Vec<Event> = Vec::new();  // Unbounded
```

**Reason:** Memory exhaustion.

**Alternative:** Bounded ring buffer.

---

### Pattern 4: Telemetry Becoming Control Plane

```
FORBIDDEN:
fn on_spike_detected() {
    adjust_scheduler();  // Telemetry controls behavior
}
```

**Reason:** Telemetry is observation, not control.

**Alternative:** Separate control system.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Timing collection | Required | Per-system timing |
| Allocation counters | Required | Per-system counts |
| Ring buffer | Required | Bounded storage |
| Simple exports | Required | JSON output |
| Spike dump | Required | Bottleneck report |

### Deferred Features

| Feature | Reason |
|---------|--------|
| Live visualization | UI concern |
| Network export | Infrastructure |
| Advanced analytics | Separate tool |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Trace visualization | UI tool |
| Remote telemetry | Network infrastructure |
| ML-based analysis | Future work |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Top bottlenecks visible | Quick identification |
| Perf regressions attributable | Root cause found |
| No guessing during optimization | Data-driven |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Telemetry overhead | Performance cost |
| Report completeness | Coverage of systems |
| Spike attribution coverage | % of spikes explained |
| Regression detection latency | Time to detect |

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

**Overall: 100%** — Engine Telemetry Spine canonical
