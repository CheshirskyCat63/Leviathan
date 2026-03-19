# ENGENE Contract Runtime (ECR)

**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical

---

## Identity

**ENGENE Contract Runtime (ECR)** — Contract-based orchestration layer between Rust systems code and low-level engine runtime.

---

## Fundamental Principle

```
engine/world owns simulation truth
ECR owns contracts, execution law, validation, telemetry, orchestration
game/sdk code lives through contracts, not raw access
```

---

## Document Index

| ID | Document | Layer | Purpose |
|----|----------|-------|---------|
| ECR_00 | [MASTER_MODEL](ECR_00_MASTER_MODEL.md) | All | Architecture overview |
| ECR_01 | [SYSTEM_CONTRACT_DSL](ECR_01_SYSTEM_CONTRACT_DSL.md) | A: Contracts | System contract definition |
| ECR_02 | [WORLD_ACCESS_VIEWS](ECR_02_WORLD_ACCESS_VIEWS.md) | A: Contracts | Narrow typed views |
| ECR_03 | [QUERY_PLANNER](ECR_03_QUERY_PLANNER.md) | B: Performance | Query path selection |
| ECR_04 | [PARALLEL_SCHEDULE_BUILDER](ECR_04_PARALLEL_SCHEDULE_BUILDER.md) | B: Performance | Execution graph building |
| ECR_05 | [HOT_PATH_ALLOCATION_GUARD](ECR_05_HOT_PATH_ALLOCATION_GUARD.md) | B: Performance | Allocation detection |
| ECR_06 | [DATA_LAYOUT_POLICY](ECR_06_DATA_LAYOUT_POLICY.md) | B: Performance | Storage layout control |
| ECR_07 | [DETERMINISTIC_EXECUTION_MODE](ECR_07_DETERMINISTIC_EXECUTION_MODE.md) | C: Reliability | Reproducible execution |
| ECR_08 | [ENGINE_TELEMETRY_SPINE](ECR_08_ENGINE_TELEMETRY_SPINE.md) | D: Observability | Runtime observability |
| ECR_09 | [UNSAFE_QUARANTINE_CORE](ECR_09_UNSAFE_QUARANTINE_CORE.md) | C: Reliability | Unsafe surface control |
| ECR_10 | [ARCHITECTURE_LAW_CHECKER](ECR_10_ARCHITECTURE_LAW_CHECKER.md) | A: Contracts | Law enforcement |
| MVP | [MVP_BOUNDARY](ECR_MVP_BOUNDARY.md) | Planning | MVP scope definition |
| Roadmap | [PHASED_ROADMAP](ECR_PHASED_ROADMAP.md) | Planning | Implementation phases |
| Risk | [RISK_MATRIX](ECR_RISK_MATRIX.md) | Planning | Risk assessment |
| Impl | [FIRST_SLICE_IMPLEMENTATION_PLAN](ECR_FIRST_SLICE_IMPLEMENTATION_PLAN.md) | Planning | Step-by-step implementation |
| Impl | [FIRST_SLICE_COMPONENT_MAP](ECR_FIRST_SLICE_COMPONENT_MAP.md) | Planning | Component definitions |
| Impl | [FIRST_SLICE_BASELINE_CHECKLIST](ECR_FIRST_SLICE_BASELINE_CHECKLIST.md) | Planning | Baseline documentation |
| Impl | [FIRST_SLICE_ACCEPTANCE_GATE](ECR_FIRST_SLICE_ACCEPTANCE_GATE.md) | Planning | Pass/fail gate |

---

## Layer Architecture

### Layer A: Contracts

**Purpose:** Discipline layer

| Subsystem | Purpose |
|-----------|---------|
| System Contract DSL | Formal system contracts |
| World Access Views | Narrow typed access |
| Architecture Law Checker | Structural enforcement |

---

### Layer B: Runtime Performance

**Purpose:** Acceleration layer

| Subsystem | Purpose |
|-----------|---------|
| Query Planner | Query path optimization |
| Parallel Schedule Builder | Parallel execution |
| Data Layout Policy | Memory efficiency |
| Hot Path Allocation Guard | Allocation discipline |

---

### Layer C: Reliability

**Purpose:** Stability layer

| Subsystem | Purpose |
|-----------|---------|
| Deterministic Execution Mode | Reproducibility |
| Unsafe Quarantine Core | Controlled unsafe |

---

### Layer D: Observability

**Purpose:** Visibility layer

| Subsystem | Purpose |
|-----------|---------|
| Engine Telemetry Spine | Runtime observability |

---

## Dependency Graph

```
ECR_01_SYSTEM_CONTRACT_DSL
    ├──► ECR_02_WORLD_ACCESS_VIEWS
    ├──► ECR_04_PARALLEL_SCHEDULE_BUILDER
    └──► ECR_10_ARCHITECTURE_LAW_CHECKER

ECR_02_WORLD_ACCESS_VIEWS
    └──► ECR_03_QUERY_PLANNER

ECR_04_PARALLEL_SCHEDULE_BUILDER
    └──► ECR_08_ENGINE_TELEMETRY_SPINE

ECR_06_DATA_LAYOUT_POLICY
    └──► ECR_03_QUERY_PLANNER

ECR_05_HOT_PATH_ALLOCATION_GUARD
    └──► ECR_08_ENGINE_TELEMETRY_SPINE

ECR_07_DETERMINISTIC_EXECUTION_MODE
    ├──► ECR_04_PARALLEL_SCHEDULE_BUILDER
    └──► ECR_03_QUERY_PLANNER

ECR_09_UNSAFE_QUARANTINE_CORE
    └──► ECR_10_ARCHITECTURE_LAW_CHECKER
```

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

## Risk Classification

### Low Risk

- Contract DSL (compile-time, static)
- Law Checker (static analysis)
- Views (type system enforced)

### Medium Risk

- Scheduler (runtime state)
- Telemetry (configurable overhead)
- Allocation Guard (instrumentation)
- Determinism Mode (performance impact)

### High Risk

- Query Planner (runtime decisions)
- Dynamic Registries (reflection, complexity)
- Smart Orchestration (hidden behavior)

---

## Performance Gains

ECR enables gains through:

| Mechanism | Potential Gain |
|-----------|----------------|
| Dense/SoA storage | 2-5x |
| Parallel batches | 2-4x |
| Query specialization | 1.5-3x |
| Zero hot allocations | 1.5-2x |
| Cache-friendly layout | 2-5x |

**Total potential:** 10-50x (combined)

**ECR does not create gains. ECR creates conditions where gains become possible.**

---

## Document Template

Each ECR document follows canonical template:

1. Purpose
2. Non-Goal
3. Scope
4. Runtime Position
5. Compile-Time Role
6. Runtime Role
7. Inputs
8. Outputs
9. Core Data Model
10. Engine Penetration Boundary
11. Required Metadata
12. Performance Model
13. Safety Model
14. Failure Modes
15. Forbidden Patterns
16. MVP
17. Deferred Work
18. Success Criteria
19. Metrics

---

## Related Documentation

- [Leviathan Canonical Documents](../canonical/) — Platform-level canonical specs
- [Leviathan Specs](../specs/) — Detailed specifications
- [Leviathan Tests](../tests/) — Test specifications

---

## Status

| Category | Count | Completion |
|----------|-------|------------|
| Master Model | 1 | 100% |
| Subsystem Specs | 10 | 100% |
| Planning Docs | 3 | 100% |
| Implementation Docs | 4 | 100% |
| **Total** | **18** | **100%** |

**ECR documentation is canonical and implementation-ready.**
