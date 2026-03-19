# ECR_PHASED_ROADMAP

**Document Type:** Canonical Planning Specification
**Status:** Required
**Version:** 1.1.0
**Date Updated:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Systems Architects

---

## Implementation Status

### Wave 1: MVP Complete ✅

| Phase | Name | Status | Duration | Tests |
|-------|------|--------|----------|-------|
| 1 | Contracts | ✅ Complete | 1 session | 15 |
| 2 | Access | ✅ Complete (Prototype) | 1 session | 11 |
| 3 | Parallelism | ✅ Complete (Prototype) | 1 session | 22 |
| 4 | Observability | ✅ Complete | 1 session | 15 |

**Wave 1 Total:** 63 tests, all passing

### Wave 2: In Progress

| Phase | Name | Status | Duration |
|-------|------|--------|----------|
| 6 | Reliability (ECR_09) | 🔄 Starting | - |
| 6 | Reliability (ECR_05, ECR_07) | ⬜ Planned | - |

---

## Purpose

Define phased implementation order for ECR with explicit entry/exit criteria, dependencies, and forbidden phase jumps.

---

## Canonical Reference

This document aligns with:
- [ECR_00_MASTER_MODEL.md](ECR_00_MASTER_MODEL.md)
- [ECR_MVP_BOUNDARY.md](ECR_MVP_BOUNDARY.md)

---

## Phase Overview

### Phase Index

| Phase | Name | Duration | Subsystems |
|-------|------|----------|------------|
| 0 | Foundation | 1-2 weeks | Infrastructure |
| 1 | Contracts | 2-3 weeks | System Contract DSL |
| 2 | Access | 2-3 weeks | World Access Views |
| 3 | Parallelism | 3-4 weeks | Parallel Schedule Builder |
| 4 | Observability | 1-2 weeks | Engine Telemetry Spine |
| 5 | Performance | 3-4 weeks | Query Planner, Data Layout Policy |
| 6 | Reliability | 2-3 weeks | Determinism, Unsafe Quarantine |
| 7 | Enforcement | 1-2 weeks | Architecture Law Checker |

**Total Duration:** 15-23 weeks

---

## Phase 0: Foundation

### Purpose

Establish infrastructure for ECR development.

### Scope

| Item | Description |
|------|-------------|
| Build system | Cargo workspace, feature flags |
| CI pipeline | Build, test, lint |
| Documentation | Structure, templates |
| Testing framework | Unit, integration, benchmark |

### Entry Criteria

| Criterion | Verification |
|-----------|--------------|
| Repository exists | Manual |
| Build system configured | `cargo build` succeeds |
| CI pipeline running | CI passes |
| Documentation structure | Files exist |

### Exit Criteria

| Criterion | Verification |
|-----------|--------------|
| Build succeeds | `cargo build` |
| Tests pass | `cargo test` |
| Lint passes | `cargo clippy` |
| Docs build | `cargo doc` |

### Deliverables

| Deliverable | Description |
|-------------|-------------|
| Cargo workspace | Multi-crate structure |
| CI configuration | GitHub Actions or equivalent |
| Doc templates | Markdown templates |
| Test infrastructure | Test harness |

### Forbidden

| Forbidden | Reason |
|-----------|--------|
| Skip CI setup | No validation |
| Skip documentation | Knowledge loss |
| Skip test framework | No quality gate |

---

## Phase 1: Contracts

### Purpose

Implement System Contract DSL for declaring system access and execution constraints.

### Scope

| Feature | Description |
|---------|-------------|
| Contract declaration | Macro/attribute for contracts |
| Contract validation | Compile-time checks |
| Contract registry | System registration |
| Required fields | phase, reads, writes, parallel, hot, deterministic |

### Entry Criteria

| Criterion | Verification |
|-----------|--------------|
| Phase 0 complete | All exit criteria pass |
| Contract DSL design | Document approved |
| Test systems identified | List of migration targets |

### Exit Criteria

| Criterion | Verification |
|-----------|--------------|
| Contracts compile | `cargo build` |
| Contracts validated | Compile-time errors for invalid |
| Registry populated | All systems registered |
| Tests pass | `cargo test` |

### Deliverables

| Deliverable | Description |
|-------------|-------------|
| Contract DSL | Macro/attribute implementation |
| Contract types | SystemDescriptor, AccessDescriptor |
| Contract registry | Registration system |
| Documentation | Contract DSL docs |
| Tests | Unit and integration tests |

### Dependencies

| Dependency | From Phase |
|------------|------------|
| Build system | Phase 0 |
| Test framework | Phase 0 |
| CI pipeline | Phase 0 |

### Forbidden

| Forbidden | Reason |
|-----------|--------|
| Runtime contract mutation | Safety |
| Implicit contracts | Safety |
| Incomplete contracts | Safety |
| Skip validation | Safety |

---

## Phase 2: Access

### Purpose

Implement World Access Views for narrow, typed access to world state.

### Scope

| Feature | Description |
|---------|-------------|
| View generation | Generate from contract |
| Component access | Read/write storage |
| Resource access | Read/write resources |
| Borrow enforcement | Rust borrow checker |
| Domain views | Domain-scoped access |

### Entry Criteria

| Criterion | Verification |
|-----------|--------------|
| Phase 1 complete | All exit criteria pass |
| View design | Document approved |
| Migration targets | List of systems to migrate |

### Exit Criteria

| Criterion | Verification |
|-----------|--------------|
| Views generated | Compile-time generation |
| Access enforced | Borrow check passes |
| Systems migrated | Target systems use views |
| Tests pass | `cargo test` |

### Deliverables

| Deliverable | Description |
|-------------|-------------|
| View types | Generated view structs |
| View builder | Construction from world |
| Access wrappers | Read/write accessors |
| Documentation | View docs |
| Tests | Unit and integration tests |

### Dependencies

| Dependency | From Phase |
|------------|------------|
| Contract DSL | Phase 1 |
| Contract registry | Phase 1 |
| System descriptors | Phase 1 |

### Forbidden

| Forbidden | Reason |
|-----------|--------|
| Bypass views | Safety |
| Escape hatch to world | Safety |
| Dynamic views | Safety |
| View caching | Lifetime issues |

---

## Phase 3: Parallelism

### Purpose

Implement Parallel Schedule Builder for automatic parallel execution.

### Scope

| Feature | Description |
|---------|-------------|
| Phase ordering | Execute phases in order |
| Dependency detection | Detect conflicts |
| Batch grouping | Group parallelizable systems |
| Worker dispatch | Execute on workers |
| Barrier insertion | Synchronization points |

### Entry Criteria

| Criterion | Verification |
|-----------|--------------|
| Phase 2 complete | All exit criteria pass |
| Schedule design | Document approved |
| Worker pool available | Thread pool configured |

### Exit Criteria

| Criterion | Verification |
|-----------|--------------|
| Schedule builds | Dependency graph created |
| Batches produced | Parallel batches generated |
| Workers execute | Systems run on workers |
| No deadlocks | Stress test passes |
| Tests pass | `cargo test` |

### Deliverables

| Deliverable | Description |
|-------------|-------------|
| Schedule builder | Graph construction |
| Batch grouper | Conflict detection |
| Worker dispatcher | Execution dispatch |
| Barrier inserter | Synchronization |
| Documentation | Schedule docs |
| Tests | Unit, integration, stress tests |

### Dependencies

| Dependency | From Phase |
|------------|------------|
| Contract DSL | Phase 1 |
| Views | Phase 2 |
| Access descriptors | Phase 2 |

### Forbidden

| Forbidden | Reason |
|-----------|--------|
| Dynamic schedule rebuild | Performance |
| Hidden reordering | Determinism |
| Ignore conflicts | Safety |
| Skip barriers | Correctness |

---

## Phase 4: Observability

### Purpose

Implement Engine Telemetry Spine for runtime observability.

### Scope

| Feature | Description |
|---------|-------------|
| Timing collection | Per-system timing |
| Allocation counters | Per-system counts |
| Ring buffer | Bounded storage |
| JSON export | Output format |
| Spike dump | Bottleneck report |

### Entry Criteria

| Criterion | Verification |
|-----------|--------------|
| Phase 3 complete | All exit criteria pass |
| Telemetry design | Document approved |

### Exit Criteria

| Criterion | Verification |
|-----------|--------------|
| Timing collected | All systems timed |
| Counters work | Allocation counts accurate |
| Export works | JSON output valid |
| Tests pass | `cargo test` |

### Deliverables

| Deliverable | Description |
|-------------|-------------|
| Telemetry buffer | Ring buffer implementation |
| Timing hooks | System timing |
| Allocation hooks | Memory tracking |
| Exporter | JSON output |
| Documentation | Telemetry docs |
| Tests | Unit and integration tests |

### Dependencies

| Dependency | From Phase |
|------------|------------|
| Schedule builder | Phase 3 |
| System registry | Phase 1 |

### Forbidden

| Forbidden | Reason |
|-----------|--------|
| Telemetry allocations | Performance |
| Blocking I/O | Performance |
| Unbounded buffers | Memory |
| Control decisions | Separation of concerns |

---

## Phase 5: Performance

### Purpose

Implement Query Planner and Data Layout Policy for performance optimization.

### Scope

| Subsystem | Features |
|-----------|----------|
| Query Planner | Path selection, heuristics |
| Data Layout Policy | Policy selection, enforcement |

### Entry Criteria

| Criterion | Verification |
|-----------|--------------|
| Phase 4 complete | All exit criteria pass |
| Performance baseline | Measurements taken |
| Optimization targets | Bottlenecks identified |

### Exit Criteria

| Criterion | Verification |
|-----------|--------------|
| Planner works | Path selection functional |
| Layout enforced | Policy matches reality |
| Performance improved | Measurable speedup |
| Tests pass | `cargo test` |

### Deliverables

| Deliverable | Description |
|-------------|-------------|
| Query planner | Path selection |
| Layout policy | Policy enforcement |
| Documentation | Performance docs |
| Tests | Unit and benchmark tests |

### Dependencies

| Dependency | From Phase |
|------------|------------|
| Views | Phase 2 |
| Telemetry | Phase 4 |

### Forbidden

| Forbidden | Reason |
|-----------|--------|
| Unbounded planner | Performance |
| Live migration | Stability |
| Silent fallback | Visibility |
| Ignore layout declaration | Correctness |

---

## Phase 6: Reliability

### Purpose

Implement Deterministic Execution Mode and Unsafe Quarantine Core.

### Scope

| Subsystem | Features |
|-----------|----------|
| Deterministic Mode | Stable execution, RNG control |
| Unsafe Quarantine | Unsafe zones, audit process |

### Entry Criteria

| Criterion | Verification |
|-----------|--------------|
| Phase 5 complete | All exit criteria pass |
| Determinism design | Document approved |
| Unsafe audit process | Checklist defined |

### Exit Criteria

| Criterion | Verification |
|-----------|--------------|
| Determinism works | Reproducible execution |
| Unsafe bounded | Count finite |
| All unsafe audited | Review complete |
| Tests pass | `cargo test` |

### Deliverables

| Deliverable | Description |
|-------------|-------------|
| Determinism mode | Stable execution |
| RNG control | Seeded random |
| Unsafe whitelist | Allowed modules |
| Audit checklist | Review process |
| Documentation | Reliability docs |
| Tests | Unit and integration tests |

### Dependencies

| Dependency | From Phase |
|------------|------------|
| Schedule builder | Phase 3 |
| Views | Phase 2 |

### Forbidden

| Forbidden | Reason |
|-----------|--------|
| Unstable iteration | Determinism |
| Hidden RNG | Determinism |
| Unsafe outside zones | Safety |
| Undocumented invariants | Safety |

---

## Phase 7: Enforcement

### Purpose

Implement Architecture Law Checker for structural enforcement.

### Scope

| Feature | Description |
|---------|-------------|
| Dependency checking | Verify allowed edges |
| Boundary checking | Verify layer separation |
| Contract checking | Verify access patterns |

### Entry Criteria

| Criterion | Verification |
|-----------|--------------|
| Phase 6 complete | All exit criteria pass |
| Law definitions | Laws documented |
| Allowed edges | Graph configured |

### Exit Criteria

| Criterion | Verification |
|-----------|--------------|
| Laws checked | All laws verified |
| CI enforcement | Build fails on violation |
| Report generated | Violation inventory |
| Tests pass | `cargo test` |

### Deliverables

| Deliverable | Description |
|-------------|-------------|
| Law checker | Static analysis |
| Allowed graph | Dependency rules |
| CI integration | Build enforcement |
| Documentation | Law docs |
| Tests | Unit tests |

### Dependencies

| Dependency | From Phase |
|------------|------------|
| Contract DSL | Phase 1 |
| Unsafe quarantine | Phase 6 |

### Forbidden

| Forbidden | Reason |
|-----------|--------|
| Laws without enforcement | Useless |
| Silent waivers | Accountability |
| Checker depends on engine | Independence |
| Mutable exceptions | Stability |

---

## Forbidden Phase Jumps

### Jump Matrix

| From | To | Allowed | Reason |
|------|-----|---------|--------|
| 0 | 1 | Yes | Normal progression |
| 0 | 2 | No | Missing contracts |
| 0 | 3 | No | Missing contracts and views |
| 1 | 2 | Yes | Normal progression |
| 1 | 3 | No | Missing views |
| 1 | 4 | No | Missing scheduler |
| 2 | 3 | Yes | Normal progression |
| 2 | 4 | No | Missing scheduler |
| 2 | 5 | No | Missing scheduler and telemetry |
| 3 | 4 | Yes | Normal progression |
| 3 | 5 | No | Missing telemetry |
| 3 | 6 | No | Missing telemetry |
| 4 | 5 | Yes | Normal progression |
| 4 | 6 | Yes | Either order acceptable |
| 4 | 7 | No | Missing reliability |
| 5 | 6 | Yes | Normal progression |
| 5 | 7 | No | Missing reliability |
| 6 | 7 | Yes | Normal progression |

### Jump Violations

| Jump | Violation | Consequence |
|------|-----------|-------------|
| Skip contracts | No access information | Undefined behavior |
| Skip views | No access enforcement | Safety violations |
| Skip scheduler | No parallelism | No performance gain |
| Skip telemetry | No measurement | Cannot validate |
| Skip performance | May be acceptable | Depends on goals |
| Skip reliability | May be acceptable | Depends on goals |

---

## Phase Dependencies Graph

```
Phase 0 (Foundation)
    │
    ▼
Phase 1 (Contracts)
    │
    ▼
Phase 2 (Access)
    │
    ▼
Phase 3 (Parallelism)
    │
    ▼
Phase 4 (Observability)
    │
    ├──────────────┐
    ▼              ▼
Phase 5       Phase 6
(Performance) (Reliability)
    │              │
    └──────┬───────┘
           ▼
       Phase 7
     (Enforcement)
```

---

## Phase Risk Assessment

| Phase | Risk Level | Primary Risk |
|-------|------------|--------------|
| 0 | Low | Infrastructure issues |
| 1 | Medium | DSL design complexity |
| 2 | Medium | Borrow checker integration |
| 3 | High | Deadlock, race conditions |
| 4 | Low | Performance overhead |
| 5 | High | Performance regression |
| 6 | Medium | Determinism verification |
| 7 | Low | False positives |

---

## Phase Checkpoints

### Weekly Checkpoints

Each phase has weekly checkpoints:

| Checkpoint | Items |
|------------|-------|
| Progress | Work completed vs planned |
| Blockers | Issues preventing progress |
| Risks | New risks identified |
| Decisions | Decisions made, pending |
| Next week | Plan for next week |

### Phase Exit Review

Before phase exit:

| Review Item | Participants |
|-------------|--------------|
| Exit criteria | Technical Lead, Architect |
| Code review | Senior Engineers |
| Test results | QA |
| Documentation | Tech Writer |
| Performance | Performance Engineer |

---

## Document Status

| Section | Completion |
|---------|------------|
| Phase Overview | 100% |
| Phase 0-7 Details | 100% |
| Forbidden Jumps | 100% |
| Dependencies | 100% |
| Risk Assessment | 100% |
| Checkpoints | 100% |

**Overall: 100%** — Phased Roadmap canonical
