# LEVIATHAN_TOPIC_INDEX

**Document Type:** Governance Specification
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** All Contributors

---

## Purpose

Map every topic to its source of truth. Prevent duplicate definitions and contradictions.

---

## Usage

**Before defining any concept:** Check this index.

**If topic exists:** Reference existing document, do not redefine.

**If topic missing:** Add to index when creating document.

---

## Core Topics

### Architecture

| Topic | Source of Truth | Document |
|-------|-----------------|----------|
| Layer model | Canonical | LEVIATHAN_LAYER_RESPONSIBILITY_MATRIX.md |
| Layer count | Canonical | 10 layers defined |
| State ownership | Canonical | LEVIATHAN_STATE_OWNERSHIP_RULES.md |
| Command dispatch | Canonical | LEVIATHAN_COMMAND_DISPATCH_SPEC.md |
| Adapter boundary | Canonical | LEVIATHAN_04_ADAPTER_BOUNDARY.md |
| Adapter capabilities | Canonical | LEVIATHAN_ADAPTER_CAPABILITY_MODEL.md |

---

### Vocabulary

| Topic | Source of Truth | Document |
|-------|-----------------|----------|
| Token types | Canonical | LEVIATHAN_VOCABULARY_FREEZE.md |
| Token count | Canonical | 10 tokens |
| Standard verbs | Canonical | 7 standard verbs |
| Common verbs | Canonical | 5 common verbs |
| App names | Canonical | 10 apps |

---

### Performance

| Topic | Source of Truth | Document |
|-------|-----------------|----------|
| Memory budget | Canonical | LEVIATHAN_07_PERF_BUDGET.md |
| Startup phases | Canonical | LEVIATHAN_CANONICAL_SOURCE_OF_TRUTH.md |
| Hint latency | Canonical | 20ms target, 50ms ceiling, 90ms violation |
| Fast path | Canonical | < 5ms |

---

### Lifecycle

| Topic | Source of Truth | Document |
|-------|-----------------|----------|
| App lifecycle | Spec | LIFECYCLE_SPEC.md |
| Command lifecycle | Spec | LIFECYCLE_SPEC.md |
| Startup sequence | Spec | STARTUP_SEQUENCE_SPEC.md |

---

### ECR

| Topic | Source of Truth | Document |
|-------|-----------------|----------|
| ECR architecture | ECR | ECR_00_MASTER_MODEL.md |
| System contract | ECR | ECR_01_SYSTEM_CONTRACT_DSL.md |
| World access view | ECR | ECR_02_WORLD_ACCESS_VIEWS.md |
| Query planner | ECR | ECR_03_QUERY_PLANNER.md |
| Parallel schedule | ECR | ECR_04_PARALLEL_SCHEDULE_BUILDER.md |
| Allocation guard | ECR | ECR_05_HOT_PATH_ALLOCATION_GUARD.md |
| Data layout | ECR | ECR_06_DATA_LAYOUT_POLICY.md |
| Determinism | ECR | ECR_07_DETERMINISTIC_EXECUTION_MODE.md |
| Telemetry | ECR | ECR_08_ENGINE_TELEMETRY_SPINE.md |
| Unsafe quarantine | ECR | ECR_09_UNSAFE_QUARANTINE_CORE.md |
| Law checker | ECR | ECR_10_ARCHITECTURE_LAW_CHECKER.md |

---

### MVP

| Topic | Source of Truth | Document |
|-------|-----------------|----------|
| MVP scope | Planning | FIRST_VERTICAL_SLICE_LOCK.md |
| MVP success | Planning | FIRST_SLICE_SUCCESS_CRITERIA.md |
| MVP failure | Planning | FIRST_SLICE_FAILURE_MODES.md |
| MVP metrics | Planning | FIRST_SLICE_METRICS.md |
| MVP out of scope | Planning | FIRST_SLICE_OUT_OF_SCOPE.md |

---

### Governance

| Topic | Source of Truth | Document |
|-------|-----------------|----------|
| Change control | Governance | LEVIATHAN_CANONICAL_CHANGE_CONTROL.md |
| Doc changes | Governance | LEVIATHAN_DOC_CHANGE_GATE.md |
| Doc review | Governance | LEVIATHAN_DOC_REVIEW_CHECKLIST.md |
| Topic index | Governance | This document |

---

### Integration

| Topic | Source of Truth | Document |
|-------|-----------------|----------|
| Leviathan/ECR boundary | Integration | LEVIATHAN_ECR_INTEGRATION_MODEL.md |
| ECR/ENGENE boundary | Integration | LEVIATHAN_ECR_INTEGRATION_MODEL.md |

---

## Frozen Values

### Numbers

| Value | Source |
|-------|--------|
| 10 layers | LAYER_RESPONSIBILITY_MATRIX |
| 10 tokens | VOCABULARY_FREEZE |
| 7 standard verbs | VOCABULARY_FREEZE |
| 5 common verbs | VOCABULARY_FREEZE |
| 10 apps | VOCABULARY_FREEZE |
| 5 startup phases | CANONICAL_SOURCE_OF_TRUTH |
| 4 MVP subsystems | FIRST_VERTICAL_SLICE_LOCK |

---

### Budgets

| Budget | Value | Source |
|--------|-------|--------|
| Memory idle | < 5MB | PERF_BUDGET |
| Memory normal | < 10MB | PERF_BUDGET |
| Memory heavy | < 15MB | PERF_BUDGET |
| Memory max | < 20MB | PERF_BUDGET |
| Hint latency target | 20ms | CANONICAL_SOURCE_OF_TRUTH |
| Hint latency ceiling | 50ms | CANONICAL_SOURCE_OF_TRUTH |
| Fast path | < 5ms | CROSS_APP_LAWS |

---

### Phases

| Phase | Timing | Source |
|-------|--------|--------|
| Phase 0: Process Load | 0-1ms | CANONICAL_SOURCE_OF_TRUTH |
| Phase 1: Argument Decode | 1-5ms | CANONICAL_SOURCE_OF_TRUTH |
| Phase 2: Core Init | 5-50ms | CANONICAL_SOURCE_OF_TRUTH |
| Phase 3: Shell Init | 50-100ms | CANONICAL_SOURCE_OF_TRUTH |
| Phase 4: Ready | 100-150ms | CANONICAL_SOURCE_OF_TRUTH |

---

## Topic Definition Rules

### Rule 1: Single Source

Each topic has exactly one source of truth.

### Rule 2: Reference, Don't Redefine

Documents reference source, do not redefine.

### Rule 3: Index Update Required

New canonical topic → update this index.

---

## Duplicate Prevention

### Before Creating Document

1. Check this index
2. Check if topic exists
3. If exists → reference existing
4. If new → add to index

### During Review

1. Verify topic not already defined
2. Verify reference to correct source
3. Verify no contradiction

---

## Document Status

| Section | Completion |
|---------|------------|
| Core Topics | 100% |
| Frozen Values | 100% |
| Topic Rules | 100% |

**Overall: 100%** — Topic Index canonical
