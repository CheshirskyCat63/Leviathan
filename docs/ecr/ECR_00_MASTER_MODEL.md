# ECR_00_MASTER_MODEL

**Document Type:** Master Architecture Specification
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Identity

**Name:** ENGENE Contract Runtime (ECR)

**Tagline:** Contract-based orchestration layer between Rust systems code and low-level engine runtime.

---

## Fundamental Principle

```
engine/world owns simulation truth
Leviathan owns contracts, execution law, validation, telemetry, orchestration
game/sdk code lives through contracts, not raw access
```

**Consequence:** ECR never owns simulation state. ECR owns discipline, access patterns, and execution guarantees.

---

## System Definition

ECR is a contract and orchestration layer that formalizes:
- Data access
- Execution order
- Layout discipline
- Performance discipline
- Safety boundaries

**ECR does NOT own:**
- Entity state
- Component data
- World truth
- Simulation logic

**ECR owns:**
- System contracts
- Access descriptors
- Execution scheduling
- Validation rules
- Telemetry spine
- Safety boundaries

---

## Layer Architecture

### Layer A: Contracts

**Purpose:** Discipline layer

| Subsystem | Document |
|-----------|----------|
| System Contract DSL | ECR_01_SYSTEM_CONTRACT_DSL.md |
| World Access Views | ECR_02_WORLD_ACCESS_VIEWS.md |
| Architecture Law Checker | ECR_10_ARCHITECTURE_LAW_CHECKER.md |

**Responsibility:** Define and enforce formal access and execution contracts.

---

### Layer B: Runtime Performance

**Purpose:** Acceleration layer

| Subsystem | Document |
|-----------|----------|
| Query Planner | ECR_03_QUERY_PLANNER.md |
| Parallel Schedule Builder | ECR_04_PARALLEL_SCHEDULE_BUILDER.md |
| Data Layout Policy | ECR_06_DATA_LAYOUT_POLICY.md |
| Hot Path Allocation Guard | ECR_05_HOT_PATH_ALLOCATION_GUARD.md |

**Responsibility:** Enable measurable performance gains through disciplined execution.

---

### Layer C: Reliability

**Purpose:** Stability layer

| Subsystem | Document |
|-----------|----------|
| Deterministic Execution Mode | ECR_07_DETERMINISTIC_EXECUTION_MODE.md |
| Unsafe Quarantine Core | ECR_09_UNSAFE_QUARANTINE_CORE.md |

**Responsibility:** Ensure reproducibility and controlled unsafe surface.

---

### Layer D: Observability

**Purpose:** Visibility layer

| Subsystem | Document |
|-----------|----------|
| Engine Telemetry Spine | ECR_08_ENGINE_TELEMETRY_SPINE.md |

**Responsibility:** Make runtime behavior measurable and attributable.

---

## Execution Pipeline Position

```
┌─────────────────────────────────────────────────────────────┐
│                     COMPILE TIME                             │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Contract DSL → Validation → Metadata Generation    │   │
│  └─────────────────────────────────────────────────────┘   │
│                           │                                  │
│                           ▼                                  │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Schedule Building → View Generation → Law Checks   │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
                            │
                            ▼
┌─────────────────────────────────────────────────────────────┐
│                      RUNTIME                                 │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Frame Start → Schedule Dispatch → System Execution │   │
│  └─────────────────────────────────────────────────────┘   │
│                           │                                  │
│                           ▼                                  │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  View Construction → Query Execution → Telemetry    │   │
│  └─────────────────────────────────────────────────────┘   │
│                           │                                  │
│                           ▼                                  │
│  ┌─────────────────────────────────────────────────────┐   │
│  │  Frame End → Metrics Flush → Next Frame             │   │
│  └─────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

---

## Performance Model

### Source of Gains

ECR enables performance gains through:

| Mechanism | Potential Gain | Source |
|-----------|----------------|--------|
| Dense/SoA storage | 2-5x | Cache locality |
| Parallel batches | 2-4x | Core utilization |
| Query specialization | 1.5-3x | Reduced branching |
| Zero hot allocations | 1.5-2x | No GC pressure |
| Cache-friendly layout | 2-5x | Memory bandwidth |

**Total potential:** 10-50x (combined, not multiplicative)

**ECR does not create gains. ECR creates conditions where gains become possible.**

### Cost Model

| Layer | Compile-Time Cost | Runtime Cost |
|-------|-------------------|--------------|
| Contracts | High | Near-zero |
| Performance | Medium | Low |
| Reliability | Low | Low-Medium |
| Observability | Low | Configurable |

---

## Safety Model

### Unsafe Surface

**Principle:** Unsafe is quarantined to specific whitelisted zones.

| Zone | Unsafe Allowed |
|------|----------------|
| Packed storage internals | Yes |
| Iterator kernels | Yes |
| Lock-free queue internals | Yes |
| Allocator wrappers | Yes |
| Executor atomics paths | Yes |
| SIMD kernels | Yes |
| Game logic | No |
| SDK code | No |
| User-facing APIs | No |

### Blast Radius

| Layer | Blast Radius |
|-------|--------------|
| Contracts | Process (compile-time) |
| Views | System |
| Scheduler | Frame |
| Storage | World |
| Unsafe zones | Documented per zone |

---

## Memory Model

### Process Lifetime

```
ECR lives within process
After game closes, ECR does not exist separately
Memory returns to OS with process
```

### Real Dangers

| Danger | Mitigation |
|--------|------------|
| Leaks before shutdown | Allocation guard, bounded metadata |
| Unstopped worker threads | Explicit shutdown sequence |
| Hung flush/release | Timeout + forced termination |
| Unbounded runtime state | Hard limits, telemetry alerts |
| Hidden daemon behavior | Forbidden by law |

### Shutdown Guarantee

```
1. Stop accepting new work
2. Flush pending operations
3. Stop workers
4. Release resources
5. Terminate
```

---

## Determinism Model

### Deterministic Mode

When enabled, fixes:

| Aspect | Fixed Value |
|--------|-------------|
| Execution order | Topological schedule |
| Batch order | Stable sort |
| Entity iteration | Stable ID order |
| RNG | Seeded |
| Event order | Timestamp + priority |
| Sorting | Stable algorithms |

### Overhead

| Mode | Overhead |
|------|----------|
| Release (off) | 0% |
| Debug (on) | 5-15% |
| CI (on) | Acceptable |

---

## Telemetry Model

### Core Metrics

| Category | Metrics |
|----------|---------|
| Timing | System time, batch time, frame time |
| Memory | Allocation count, bytes, peaks |
| Parallelism | Worker occupancy, queue depth, contention |
| Storage | Scan count, hit rate, layout efficiency |
| Scheduling | Batch count, barrier count, conflicts |

### Overhead Model

| Mode | Overhead |
|------|----------|
| Off | 0% |
| Counters only | < 1% |
| Full tracing | 5-20% |

---

## Dependency Graph

```
ECR_01_SYSTEM_CONTRACT_DSL
    │
    ├──► ECR_02_WORLD_ACCESS_VIEWS
    │
    ├──► ECR_04_PARALLEL_SCHEDULE_BUILDER
    │
    └──► ECR_10_ARCHITECTURE_LAW_CHECKER

ECR_02_WORLD_ACCESS_VIEWS
    │
    └──► ECR_03_QUERY_PLANNER

ECR_04_PARALLEL_SCHEDULE_BUILDER
    │
    └──► ECR_08_ENGINE_TELEMETRY_SPINE

ECR_06_DATA_LAYOUT_POLICY
    │
    └──► ECR_03_QUERY_PLANNER

ECR_05_HOT_PATH_ALLOCATION_GUARD
    │
    └──► ECR_08_ENGINE_TELEMETRY_SPINE

ECR_07_DETERMINISTIC_EXECUTION_MODE
    │
    ├──► ECR_04_PARALLEL_SCHEDULE_BUILDER
    │
    └──► ECR_03_QUERY_PLANNER

ECR_09_UNSAFE_QUARANTINE_CORE
    │
    └──► ECR_10_ARCHITECTURE_LAW_CHECKER
```

---

## Risk Classification

### Low Risk

| Subsystem | Risk Level | Reason |
|-----------|------------|--------|
| Contract DSL | Low | Compile-time, static |
| Law Checker | Low | Static analysis |
| Views | Low | Type system enforced |

### Medium Risk

| Subsystem | Risk Level | Reason |
|-----------|------------|--------|
| Scheduler | Medium | Runtime state |
| Telemetry | Medium | Configurable overhead |
| Allocation Guard | Medium | Instrumentation |
| Determinism Mode | Medium | Performance impact |

### High Risk

| Subsystem | Risk Level | Reason |
|-----------|------------|--------|
| Query Planner | High | Runtime decisions |
| Dynamic Registries | High | Reflection, complexity |
| Smart Orchestration | High | Hidden behavior |
| Runtime Decision Systems | High | Unpredictability |

---

## MVP Priority

### Wave 1: Foundation

| Priority | Subsystem | Rationale |
|----------|-----------|-----------|
| 1 | System Contract DSL | All else depends on it |
| 2 | World Access Views | Access discipline |
| 3 | Parallel Schedule Builder | Performance gains |
| 4 | Engine Telemetry Spine | Measurability |

**Delivers:** Contract + Access + Parallelism + Observability

---

### Wave 2: Performance

| Priority | Subsystem | Rationale |
|----------|-----------|-----------|
| 5 | Query Planner | Query optimization |
| 6 | Data Layout Policy | Memory efficiency |
| 7 | Hot Path Allocation Guard | Allocation discipline |

**Delivers:** Query specialization + Layout control + Allocation safety

---

### Wave 3: Maturity

| Priority | Subsystem | Rationale |
|----------|-----------|-----------|
| 8 | Deterministic Execution Mode | Reproducibility |
| 9 | Unsafe Quarantine Core | Safety surface control |
| 10 | Architecture Law Checker | Structural enforcement |

**Delivers:** Reproducibility + Controlled unsafe + Law enforcement

---

## Success Criteria

### Technical

| Criterion | Measurement |
|-----------|-------------|
| Performance | Measurable speedup vs baseline |
| Safety | Bounded unsafe surface |
| Determinism | Reproducible execution |
| Observability | Attributable bottlenecks |

### Process

| Criterion | Measurement |
|-----------|-------------|
| Architecture drift | Caught by law checker |
| Onboarding | Executable rules |
| Code review | Visible access boundaries |

---

## Document Index

| ID | Document | Layer |
|----|----------|-------|
| ECR_00 | MASTER_MODEL | All |
| ECR_01 | SYSTEM_CONTRACT_DSL | A: Contracts |
| ECR_02 | WORLD_ACCESS_VIEWS | A: Contracts |
| ECR_03 | QUERY_PLANNER | B: Performance |
| ECR_04 | PARALLEL_SCHEDULE_BUILDER | B: Performance |
| ECR_05 | HOT_PATH_ALLOCATION_GUARD | B: Performance |
| ECR_06 | DATA_LAYOUT_POLICY | B: Performance |
| ECR_07 | DETERMINISTIC_EXECUTION_MODE | C: Reliability |
| ECR_08 | ENGINE_TELEMETRY_SPINE | D: Observability |
| ECR_09 | UNSAFE_QUARANTINE_CORE | C: Reliability |
| ECR_10 | ARCHITECTURE_LAW_CHECKER | A: Contracts |

---

## Document Status

| Section | Completion |
|---------|------------|
| Identity | 100% |
| Fundamental Principle | 100% |
| Layer Architecture | 100% |
| Execution Pipeline | 100% |
| Performance Model | 100% |
| Safety Model | 100% |
| Memory Model | 100% |
| Determinism Model | 100% |
| Telemetry Model | 100% |
| Dependency Graph | 100% |
| Risk Classification | 100% |
| MVP Priority | 100% |
| Success Criteria | 100% |

**Overall: 100%** — Master model canonical
