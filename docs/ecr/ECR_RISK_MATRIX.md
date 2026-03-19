# ECR_RISK_MATRIX

**Document Type:** Canonical Planning Specification
**Status:** Required
**Version:** 1.1.0
**Date Updated:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Systems Architects

---

## Implementation Status

### Risks Resolved by Implementation

| Risk | Subsystem | Resolution | Evidence |
|------|-----------|------------|----------|
| Contract model insufficient | ECR_01 | ✅ Proven sufficient | `SystemDescriptor` works |
| View model insufficient | ECR_02 | ✅ Proven sufficient | `ViewBuilder` restricts access |
| Schedule model insufficient | ECR_04 | ✅ Proven sufficient | `ScheduleBatch` groups systems |
| Timing model insufficient | ECR_08 | ✅ Proven sufficient | `TelemetryCollector` works |
| DSL complexity too high | ECR_01 | ✅ Manageable | `#[system]` macro simple |
| Borrow integration fails | ECR_02 | ✅ Works | Prototype proves pattern |
| Conflict detection wrong | ECR_04 | ✅ Correct | `conflicts()` tested |
| Telemetry overhead high | ECR_08 | ✅ Minimal | 100 systems < 100ms |

### Risks Remaining

| Risk | Status | Mitigation |
|------|--------|------------|
| Real engine integration | ⚠️ Open | Wave 2+ |
| Multithreading complexity | ⚠️ Open | Wave 2+ |
| Performance at scale | ⚠️ Open | Wave 3+ |
| Query complexity | ⚠️ Open | Wave 3+ |

---

## Purpose

Provide comprehensive risk assessment for all ECR subsystems across multiple dimensions.

---

## Canonical Reference

This document aligns with:
- [ECR_00_MASTER_MODEL.md](ECR_00_MASTER_MODEL.md)
- [ECR_MVP_BOUNDARY.md](ECR_MVP_BOUNDARY.md)
- [ECR_PHASED_ROADMAP.md](ECR_PHASED_ROADMAP.md)

---

## Risk Dimensions

### Dimension Definitions

| Dimension | Scale | Description |
|-----------|-------|-------------|
| Runtime Overhead | 0-10 | Performance cost during execution (0 = none, 10 = heavy) |
| Memory Overhead | 0-10 | Memory cost during execution (0 = none, 10 = heavy) |
| Complexity Risk | 0-10 | Implementation and maintenance complexity (0 = simple, 10 = very complex) |
| Stability Risk | 0-10 | Risk of crashes, hangs, undefined behavior (0 = stable, 10 = fragile) |
| Speed Upside | 0-10 | Potential performance gain (0 = none, 10 = major) |
| Safety Upside | 0-10 | Improvement in safety guarantees (0 = none, 10 = major) |
| MVP Readiness | 0-10 | Readiness for MVP inclusion (0 = not ready, 10 = ready) |

---

## Subsystem Risk Matrix

### ECR_01: System Contract DSL

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 0 | Compile-time only, no runtime cost |
| Memory Overhead | 0 | Static descriptors, no runtime allocation |
| Complexity Risk | 4 | DSL design, macro complexity |
| Stability Risk | 1 | Compile-time validation, low runtime risk |
| Speed Upside | 2 | Enables optimizations, indirect gain |
| Safety Upside | 8 | Formal access declaration, major safety gain |
| MVP Readiness | 10 | Foundation, required for all else |

**Risk Summary:** Low runtime risk, medium design complexity, high safety value.

---

### ECR_02: World Access Views

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 1 | Minimal, zero-cost abstraction |
| Memory Overhead | 1 | Stack-allocated, minimal |
| Complexity Risk | 5 | Borrow checker integration, type generation |
| Stability Risk | 2 | Borrow violations caught at compile-time |
| Speed Upside | 3 | Enables parallelism, indirect gain |
| Safety Upside | 9 | Access enforcement, major safety gain |
| MVP Readiness | 10 | Required for access discipline |

**Risk Summary:** Low runtime risk, medium complexity, major safety value.

---

### ECR_03: Query Planner

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 3 | Decision overhead, bounded |
| Memory Overhead | 2 | Metadata, bounded |
| Complexity Risk | 7 | Heuristic design, path selection |
| Stability Risk | 4 | Wrong path selection, performance impact |
| Speed Upside | 7 | Query optimization, major gain |
| Safety Upside | 2 | Indirect safety through predictability |
| MVP Readiness | 4 | Not required for MVP |

**Risk Summary:** Medium runtime risk, high complexity, major performance gain.

---

### ECR_04: Parallel Schedule Builder

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 2 | Schedule dispatch, minimal |
| Memory Overhead | 2 | Schedule graph, bounded |
| Complexity Risk | 7 | Dependency detection, parallelism |
| Stability Risk | 5 | Deadlocks, race conditions possible |
| Speed Upside | 8 | Parallel execution, major gain |
| Safety Upside | 6 | Formal parallelism, safety gain |
| MVP Readiness | 10 | Required for performance validation |

**Risk Summary:** Medium-high complexity, high stability risk, major performance gain.

---

### ECR_05: Hot Path Allocation Guard

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 4 | Counter overhead, configurable |
| Memory Overhead | 2 | Per-thread counters, bounded |
| Complexity Risk | 4 | Hook integration, threshold logic |
| Stability Risk | 2 | Diagnostic only, low impact |
| Speed Upside | 1 | Indirect, prevents regressions |
| Safety Upside | 5 | Allocation discipline, safety gain |
| MVP Readiness | 4 | Not required for MVP |

**Risk Summary:** Medium overhead, low complexity, diagnostic value.

---

### ECR_06: Data Layout Policy

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 1 | Policy lookup, minimal |
| Memory Overhead | 3 | Layout metadata, bounded |
| Complexity Risk | 6 | Policy selection, enforcement |
| Stability Risk | 3 | Layout mismatch, performance impact |
| Speed Upside | 8 | Cache efficiency, major gain |
| Safety Upside | 2 | Indirect safety through predictability |
| MVP Readiness | 4 | Not required for MVP |

**Risk Summary:** Low overhead, medium complexity, major performance gain.

---

### ECR_07: Deterministic Execution Mode

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 5 | Stable ordering, validation |
| Memory Overhead | 2 | Recording buffer, bounded |
| Complexity Risk | 5 | Order enforcement, RNG control |
| Stability Risk | 2 | Debug mode, low production impact |
| Speed Upside | 0 | May reduce performance |
| Safety Upside | 7 | Reproducibility, major reliability gain |
| MVP Readiness | 4 | Not required for MVP |

**Risk Summary:** Medium overhead, medium complexity, major reliability gain.

---

### ECR_08: Engine Telemetry Spine

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 3 | Timing, counters, configurable |
| Memory Overhead | 3 | Ring buffers, bounded |
| Complexity Risk | 4 | Buffer management, export |
| Stability Risk | 2 | Diagnostic, low impact |
| Speed Upside | 1 | Indirect, enables optimization |
| Safety Upside | 3 | Observability, indirect safety |
| MVP Readiness | 10 | Required for measurability |

**Risk Summary:** Medium overhead, low complexity, observability value.

---

### ECR_09: Unsafe Quarantine Core

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 0 | Compile-time only |
| Memory Overhead | 0 | No runtime cost |
| Complexity Risk | 3 | Whitelist, audit process |
| Stability Risk | 1 | Compile-time enforcement |
| Speed Upside | 0 | No performance gain |
| Safety Upside | 9 | Controlled unsafe, major safety gain |
| MVP Readiness | 4 | Not required for MVP |

**Risk Summary:** No runtime risk, low complexity, major safety value.

---

### ECR_10: Architecture Law Checker

| Dimension | Score | Rationale |
|-----------|-------|-----------|
| Runtime Overhead | 0 | Compile-time only |
| Memory Overhead | 0 | No runtime cost |
| Complexity Risk | 4 | Graph analysis, rule engine |
| Stability Risk | 1 | Compile-time enforcement |
| Speed Upside | 0 | No performance gain |
| Safety Upside | 7 | Structural enforcement, safety gain |
| MVP Readiness | 4 | Not required for MVP |

**Risk Summary:** No runtime risk, medium complexity, structural safety value.

---

## Summary Matrix

### By Subsystem

| Subsystem | Runtime | Memory | Complexity | Stability | Speed | Safety | MVP |
|-----------|---------|--------|------------|-----------|-------|--------|-----|
| 01 Contract DSL | 0 | 0 | 4 | 1 | 2 | 8 | 10 |
| 02 Views | 1 | 1 | 5 | 2 | 3 | 9 | 10 |
| 03 Query Planner | 3 | 2 | 7 | 4 | 7 | 2 | 4 |
| 04 Scheduler | 2 | 2 | 7 | 5 | 8 | 6 | 10 |
| 05 Alloc Guard | 4 | 2 | 4 | 2 | 1 | 5 | 4 |
| 06 Layout Policy | 1 | 3 | 6 | 3 | 8 | 2 | 4 |
| 07 Determinism | 5 | 2 | 5 | 2 | 0 | 7 | 4 |
| 08 Telemetry | 3 | 3 | 4 | 2 | 1 | 3 | 10 |
| 09 Unsafe Core | 0 | 0 | 3 | 1 | 0 | 9 | 4 |
| 10 Law Checker | 0 | 0 | 4 | 1 | 0 | 7 | 4 |

### By Risk Category

#### Low Risk (0-3)

| Subsystem | Runtime | Memory | Stability |
|-----------|---------|--------|-----------|
| Contract DSL | 0 | 0 | 1 |
| Views | 1 | 1 | 2 |
| Layout Policy | 1 | 3 | 3 |
| Telemetry | 3 | 3 | 2 |
| Unsafe Core | 0 | 0 | 1 |
| Law Checker | 0 | 0 | 1 |

#### Medium Risk (4-6)

| Subsystem | Complexity | Stability |
|-----------|------------|-----------|
| Contract DSL | 4 | - |
| Views | 5 | - |
| Alloc Guard | 4 | - |
| Determinism | 5 | - |
| Query Planner | - | 4 |

#### High Risk (7-10)

| Subsystem | Complexity | Stability | Speed Upside |
|-----------|------------|-----------|--------------|
| Query Planner | 7 | - | 7 |
| Scheduler | 7 | 5 | 8 |
| Layout Policy | - | - | 8 |

---

## Risk Mitigation Strategies

### High Complexity Mitigation

| Subsystem | Strategy |
|-----------|----------|
| Query Planner | Bounded heuristics, telemetry-backed, manual override |
| Scheduler | Formal verification of graph, extensive testing, deadlock detection |
| Layout Policy | Manual selection first, no auto-migration, explicit policy |

### High Stability Risk Mitigation

| Subsystem | Strategy |
|-----------|----------|
| Scheduler | Stress testing, deadlock detection, timeout mechanisms |
| Query Planner | Fallback paths, validation, telemetry visibility |

### High Runtime Overhead Mitigation

| Subsystem | Strategy |
|-----------|----------|
| Determinism | Feature-gated, debug mode only |
| Alloc Guard | Configurable, counter-only mode |
| Telemetry | Feature-gated, bounded buffers |

---

## MVP Decision Matrix

### MVP Required

| Subsystem | Reason |
|-----------|--------|
| Contract DSL | Foundation for all else |
| Views | Access discipline |
| Scheduler | Performance validation |
| Telemetry | Measurability |

### MVP Deferred

| Subsystem | Reason |
|-----------|--------|
| Query Planner | Not required for validation |
| Layout Policy | Not required for validation |
| Alloc Guard | Not required for validation |
| Determinism | Not required for validation |
| Unsafe Core | Not required for validation |
| Law Checker | Not required for validation |

---

## Upside Analysis

### Speed Upside

| Subsystem | Score | Potential Gain |
|-----------|-------|----------------|
| Scheduler | 8 | 2-4x (parallelism) |
| Layout Policy | 8 | 2-5x (cache locality) |
| Query Planner | 7 | 1.5-3x (query optimization) |
| Views | 3 | Enables parallelism |
| Contract DSL | 2 | Enables optimizations |

### Safety Upside

| Subsystem | Score | Safety Gain |
|-----------|-------|-------------|
| Views | 9 | Access enforcement |
| Unsafe Core | 9 | Controlled unsafe |
| Contract DSL | 8 | Formal access declaration |
| Determinism | 7 | Reproducibility |
| Law Checker | 7 | Structural enforcement |
| Scheduler | 6 | Formal parallelism |

---

## Risk vs Value Quadrant

```
                    High Value
                         │
        ┌────────────────┼────────────────┐
        │                │                │
        │  Views (9)     │  Scheduler (8) │
        │  Safety: 9     │  Speed: 8      │
        │  Risk: Low     │  Risk: Med     │
        │                │                │
Low Risk├────────────────┼────────────────┤High Risk
        │                │                │
        │  Contract (8)  │  Query (7)     │
        │  Safety: 8     │  Speed: 7      │
        │  Risk: Low     │  Risk: Med     │
        │                │                │
        └────────────────┼────────────────┘
                         │
                    Low Value
```

---

## Recommendation

### Immediate Implementation (MVP)

| Priority | Subsystem | Reason |
|----------|-----------|--------|
| 1 | Contract DSL | Foundation, low risk, high safety |
| 2 | Views | Access, low risk, high safety |
| 3 | Scheduler | Performance, medium risk, high speed |
| 4 | Telemetry | Observability, low risk, measurability |

### Second Wave

| Priority | Subsystem | Reason |
|----------|-----------|--------|
| 5 | Unsafe Core | Safety, no risk, high value |
| 6 | Determinism | Reliability, medium risk, high value |
| 7 | Alloc Guard | Diagnostics, low risk, medium value |

### Third Wave

| Priority | Subsystem | Reason |
|----------|-----------|--------|
| 8 | Law Checker | Enforcement, no risk, medium value |
| 9 | Layout Policy | Performance, medium risk, high speed |
| 10 | Query Planner | Performance, high risk, high speed |

---

## Document Status

| Section | Completion |
|---------|------------|
| Risk Dimensions | 100% |
| Subsystem Assessments | 100% |
| Summary Matrix | 100% |
| Mitigation Strategies | 100% |
| MVP Decisions | 100% |
| Upside Analysis | 100% |
| Recommendations | 100% |

**Overall: 100%** — Risk Matrix canonical
