# ECR_MVP_BOUNDARY

**Document Type:** Canonical Planning Specification
**Status:** Required
**Version:** 1.1.0
**Date Updated:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Systems Architects

---

## Implementation Status

**Wave 1 Status:** ✅ COMPLETE

| Stage | Description | Status | Tests | Crates |
|-------|-------------|--------|-------|--------|
| A1 | Contract Type Kernel | ✅ Implemented | 5 | `engene-runtime-contract` |
| A2 | Contract Registry | ✅ Implemented | 4 | `engene-runtime-contract` |
| A3 | Macro Layer | ✅ Implemented | 6 | `leviathan-macros` |
| B1 | ViewBuilder Prototype | ✅ Implemented | 11 | `engene-world` (prototype) |
| C1 | Schedule Prototype | ✅ Implemented | 22 | `engene-scheduler` |
| D1 | Telemetry Integration | ✅ Implemented | 15 | `engene-telemetry` |

**Total Tests:** 63 passed, 0 failed

**Implementation Duration:** 1 session

---

## Purpose

Define exact boundary between MVP (first 10%) and full system. Establish what is required, what is forbidden, and what proves success.

---

## Canonical Reference

This document aligns with:
- [ECR_00_MASTER_MODEL.md](ECR_00_MASTER_MODEL.md)
- [ECR_01_SYSTEM_CONTRACT_DSL.md](ECR_01_SYSTEM_CONTRACT_DSL.md)
- [ECR_02_WORLD_ACCESS_VIEWS.md](ECR_02_WORLD_ACCESS_VIEWS.md)
- [ECR_04_PARALLEL_SCHEDULE_BUILDER.md](ECR_04_PARALLEL_SCHEDULE_BUILDER.md)
- [ECR_08_ENGINE_TELEMETRY_SPINE.md](ECR_08_ENGINE_TELEMETRY_SPINE.md)

---

## MVP Definition

### What Is MVP

MVP is the minimum implementation that:

1. Proves the architecture works
2. Delivers measurable value
3. Enables validation of core assumptions
4. Does NOT include convenience features
5. Does NOT include optimization beyond baseline

### MVP Scope

**Target:** 10% of full ECR functionality, 100% of critical path.

---

## MVP Inclusions

### Required Subsystems

| Subsystem | MVP Scope | Rationale |
|-----------|-----------|-----------|
| System Contract DSL | Required | Foundation for all else |
| World Access Views | Required | Access discipline |
| Parallel Schedule Builder | Required | Performance validation |
| Engine Telemetry Spine | Required | Measurability |

### Required Features Per Subsystem

#### System Contract DSL (MVP)

| Feature | Required | Description |
|---------|----------|-------------|
| Contract declaration | Yes | Declare reads/writes/phase |
| Contract validation | Yes | Compile-time checks |
| Contract registry | Yes | System registration |
| Determinism flag | Yes | Mark deterministic systems |
| Hot flag | Yes | Mark hot systems |
| Parallel flag | Yes | Mark parallel eligibility |

**Deferred:**
- Conditional contracts
- Contract inheritance
- Contract composition
- Runtime contract mutation

---

#### World Access Views (MVP)

| Feature | Required | Description |
|---------|----------|-------------|
| View generation | Yes | Generate from contract |
| Component access | Yes | Read/write storage |
| Resource access | Yes | Read/write resources |
| Borrow enforcement | Yes | Rust borrow checker |
| Domain views | Yes | Domain-scoped access |

**Deferred:**
- View composition
- View inheritance
- Dynamic views
- View caching

---

#### Parallel Schedule Builder (MVP)

| Feature | Required | Description |
|---------|----------|-------------|
| Phase ordering | Yes | Execute phases in order |
| Dependency detection | Yes | Detect conflicts |
| Batch grouping | Yes | Group parallelizable systems |
| Worker dispatch | Yes | Execute on workers |
| Barrier insertion | Yes | Synchronization points |

**Deferred:**
- Dynamic load balancing
- Adaptive batch sizing
- Cross-frame scheduling
- Priority scheduling

---

#### Engine Telemetry Spine (MVP)

| Feature | Required | Description |
|---------|----------|-------------|
| Timing collection | Yes | Per-system timing |
| Allocation counters | Yes | Per-system counts |
| Ring buffer | Yes | Bounded storage |
| JSON export | Yes | Output format |
| Spike dump | Yes | Bottleneck report |

**Deferred:**
- Live visualization
- Network export
- Advanced analytics
- ML-based analysis

---

## MVP Exclusions

### Explicitly Forbidden in MVP

| Category | Forbidden | Reason |
|----------|-----------|--------|
| Subsystems | Query Planner | Not required for validation |
| Subsystems | Data Layout Policy | Not required for validation |
| Subsystems | Hot Path Allocation Guard | Not required for validation |
| Subsystems | Deterministic Execution Mode | Not required for validation |
| Subsystems | Unsafe Quarantine Core | Not required for validation |
| Subsystems | Architecture Law Checker | Not required for validation |

### Features Forbidden in MVP

| Subsystem | Forbidden Feature | Reason |
|-----------|-------------------|--------|
| Contract DSL | Conditional contracts | Complexity |
| Contract DSL | Contract inheritance | Complexity |
| Contract DSL | Runtime mutation | Safety |
| Views | Dynamic views | Safety |
| Views | View caching | Lifetime issues |
| Scheduler | Dynamic load balancing | Complexity |
| Scheduler | Adaptive sizing | Complexity |
| Telemetry | Live visualization | UI concern |
| Telemetry | Network export | Infrastructure |

### Patterns Forbidden in MVP

| Pattern | Forbidden | Reason |
|---------|-----------|--------|
| Hidden access | Systems bypassing views | Safety |
| Implicit contracts | Systems without contracts | Safety |
| Dynamic scheduling | Schedule rebuilt every frame | Performance |
| Unbounded telemetry | Infinite log retention | Memory |
| Magic orchestration | Hidden runtime decisions | Debuggability |

---

## Required Proof Points

### Proof Point 1: Contract Completeness

**Statement:** All hot systems have complete contracts.

**Measurement:**
- Count of hot systems with contracts
- Count of hot systems without contracts
- Target: 100% coverage

**Verification:**
```
for system in hot_systems:
    assert!(system.has_contract())
    assert!(system.contract.reads.is_complete())
    assert!(system.contract.writes.is_complete())
    assert!(system.contract.phase.is_defined())
    assert!(system.contract.parallel.is_defined())
```

---

### Proof Point 2: Access Discipline

**Statement:** No system accesses world directly.

**Measurement:**
- Count of systems using `&mut World`
- Count of systems using views
- Target: 0 direct access in hot systems

**Verification:**
```
for system in hot_systems:
    assert!(!system.uses_mut_world())
    assert!(system.uses_view())
```

---

### Proof Point 3: Parallel Execution

**Statement:** Scheduler produces parallel batches.

**Measurement:**
- Count of sequential systems
- Count of parallel batches
- Batch occupancy rate
- Target: > 50% parallel occupancy

**Verification:**
```
schedule = build_schedule(systems)
assert!(schedule.batches.len() > 1)
assert!(average_batch_size > 1)
assert!(worker_occupancy > 0.5)
```

---

### Proof Point 4: Measurability

**Statement:** All systems are timed.

**Measurement:**
- Count of systems with timing data
- Count of systems without timing data
- Target: 100% coverage

**Verification:**
```
for system in systems:
    assert!(telemetry.has_timing(system.id))
```

---

### Proof Point 5: Performance Baseline

**Statement:** MVP does not regress baseline.

**Measurement:**
- Frame time before MVP
- Frame time after MVP
- Target: No regression, or improvement

**Verification:**
```
baseline_frame_time = measure_baseline()
mvp_frame_time = measure_mvp()
assert!(mvp_frame_time <= baseline_frame_time * 1.05)  // Max 5% regression
```

---

### Proof Point 6: Stability

**Statement:** MVP runs without crashes.

**Measurement:**
- Crash count during test run
- Hang count during test run
- Target: 0 crashes, 0 hangs

**Verification:**
```
run_duration = 60s
crash_count = run_test(run_duration)
assert!(crash_count == 0)
```

---

## Phase Gates

### Gate 1: Contract Foundation

**Entry Criteria:**
- Contract DSL design complete
- Contract DSL implementation started

**Exit Criteria:**
- All proof points 1-2 pass
- Contract DSL compiles
- Contract registry works

**Blocking Issues:**
- Contract DSL does not compile
- Contracts not validated
- Registry not functional

---

### Gate 2: Access Discipline

**Entry Criteria:**
- Gate 1 passed
- View generation design complete

**Exit Criteria:**
- Proof point 2 passes
- Views generated for migrated systems
- Borrow enforcement works

**Blocking Issues:**
- Views not generated
- Borrow violations not caught
- Systems still use &mut World

---

### Gate 3: Parallel Execution

**Entry Criteria:**
- Gate 2 passed
- Schedule builder design complete

**Exit Criteria:**
- Proof points 3-4 pass
- Schedule produces batches
- Workers execute batches

**Blocking Issues:**
- No batches produced
- Workers not executing
- Deadlocks or hangs

---

### Gate 4: Measurability

**Entry Criteria:**
- Gate 3 passed
- Telemetry design complete

**Exit Criteria:**
- Proof points 4-6 pass
- Timing data collected
- JSON export works

**Blocking Issues:**
- Timing not collected
- Export fails
- Crashes or hangs

---

## MVP Success Criteria

### Technical Criteria

| Criterion | Measurement | Target |
|-----------|-------------|--------|
| Contract coverage | % of hot systems with contracts | 100% |
| View migration | % of hot systems using views | 100% |
| Parallel occupancy | % of workers utilized | > 50% |
| Telemetry coverage | % of systems timed | 100% |
| Performance | Frame time vs baseline | No regression |
| Stability | Crashes per hour | 0 |

### Process Criteria

| Criterion | Measurement | Target |
|-----------|-------------|--------|
| Documentation | % of MVP features documented | 100% |
| Tests | % of MVP features tested | 100% |
| Code review | All code reviewed | Yes |
| CI passing | All CI checks pass | Yes |

---

## MVP Failure Criteria

### Automatic Failure

| Condition | Consequence |
|-----------|-------------|
| Crash in MVP | MVP failed, must fix |
| Hang in MVP | MVP failed, must fix |
| Contract not enforced | MVP failed, must fix |
| View bypass possible | MVP failed, must fix |
| Scheduler deadlock | MVP failed, must fix |
| Telemetry crash | MVP failed, must fix |

### Conditional Failure

| Condition | Consequence |
|-----------|-------------|
| Performance regression > 5% | Investigate, may require fix |
| Parallel occupancy < 50% | Investigate, may be acceptable |
| Telemetry overhead > 5% | Investigate, may need tuning |

---

## Forbidden Phase Jumps

### Jump 1: Skip Contract DSL

```
FORBIDDEN: Implement views without contracts
```

**Reason:** Views require contract metadata.

**Consequence:** Undefined access patterns, safety violations.

---

### Jump 2: Skip Views

```
FORBIDDEN: Implement scheduler without views
```

**Reason:** Scheduler needs access information.

**Consequence:** Cannot detect conflicts, parallelism unsafe.

---

### Jump 3: Skip Scheduler

```
FORBIDDEN: Implement telemetry without scheduler
```

**Reason:** Telemetry measures schedule execution.

**Consequence:** No parallelism, no performance gain.

---

### Jump 4: Skip Telemetry

```
FORBIDDEN: Declare MVP complete without telemetry
```

**Reason:** Cannot prove success without measurement.

**Consequence:** Cannot validate MVP.

---

## MVP Timeline

### Estimated Duration

| Phase | Duration | Cumulative |
|-------|----------|------------|
| Gate 1: Contract DSL | 2-3 weeks | 2-3 weeks |
| Gate 2: Views | 2-3 weeks | 4-6 weeks |
| Gate 3: Scheduler | 3-4 weeks | 7-10 weeks |
| Gate 4: Telemetry | 1-2 weeks | 8-12 weeks |

**Total MVP Duration:** 8-12 weeks

---

## Post-MVP Priorities

### Immediately After MVP

| Priority | Subsystem | Rationale |
|----------|-----------|-----------|
| 1 | Hot Path Allocation Guard | Safety |
| 2 | Deterministic Execution Mode | Reliability |
| 3 | Architecture Law Checker | Enforcement |

### Second Wave

| Priority | Subsystem | Rationale |
|----------|-----------|-----------|
| 4 | Query Planner | Performance |
| 5 | Data Layout Policy | Performance |
| 6 | Unsafe Quarantine Core | Safety |

---

## Document Status

| Section | Completion |
|---------|------------|
| MVP Definition | 100% |
| MVP Inclusions | 100% |
| MVP Exclusions | 100% |
| Required Proof Points | 100% |
| Phase Gates | 100% |
| Success Criteria | 100% |
| Failure Criteria | 100% |
| Forbidden Phase Jumps | 100% |
| Timeline | 100% |

**Overall: 100%** — MVP Boundary canonical
