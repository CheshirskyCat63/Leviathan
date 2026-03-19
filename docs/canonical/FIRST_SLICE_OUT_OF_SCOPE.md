# FIRST_SLICE_OUT_OF_SCOPE

**Document Type:** Governance Specification
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** All Contributors

---

## Purpose

Explicitly define what is NOT in first vertical slice. Prevent scope creep through explicit exclusion.

---

## Canonical Reference

This document aligns with:
- [FIRST_VERTICAL_SLICE_LOCK.md](FIRST_VERTICAL_SLICE_LOCK.md)
- [ECR_MVP_BOUNDARY.md](../ecr/ECR_MVP_BOUNDARY.md)

---

## Out of Scope: Subsystems

### Excluded ECR Subsystems

| ID | Subsystem | Reason | Wave |
|----|-----------|--------|------|
| ECR_03 | Query Planner | Not required for validation | 2 |
| ECR_05 | Hot Path Allocation Guard | Not required for validation | 2 |
| ECR_06 | Data Layout Policy | Not required for validation | 3 |
| ECR_07 | Deterministic Execution Mode | Not required for validation | 2 |
| ECR_09 | Unsafe Quarantine Core | Not required for validation | 2 |
| ECR_10 | Architecture Law Checker | Not required for validation | 3 |

**Count:** 6 subsystems excluded

**Total ECR subsystems:** 10

**MVP subsystems:** 4 (40%)

---

## Out of Scope: Features

### System Contract DSL (ECR_01)

| Feature | Status | Reason |
|---------|--------|--------|
| Conditional contracts | Out of scope | Complexity |
| Contract inheritance | Out of scope | Complexity |
| Contract composition | Out of scope | Complexity |
| Dynamic contracts | Out of scope | Safety |
| Contract versioning | Out of scope | Not needed |

---

### World Access Views (ECR_02)

| Feature | Status | Reason |
|---------|--------|--------|
| View composition | Out of scope | Complexity |
| Dynamic views | Out of scope | Safety |
| View caching | Out of scope | Lifetime issues |
| View serialization | Out of scope | Not needed |
| View versioning | Out of scope | Not needed |

---

### Parallel Schedule Builder (ECR_04)

| Feature | Status | Reason |
|---------|--------|--------|
| Dynamic load balancing | Out of scope | Complexity |
| Adaptive worker sizing | Out of scope | Complexity |
| Work stealing | Out of scope | Complexity |
| Priority scheduling | Out of scope | Not needed |
| Dependency hot-swap | Out of scope | Safety |

---

### Engine Telemetry Spine (ECR_08)

| Feature | Status | Reason |
|---------|--------|--------|
| Live visualization | Out of scope | Not needed |
| Network export | Out of scope | Not needed |
| Historical storage | Out of scope | Memory |
| Alerting | Out of scope | Not needed |
| Custom metrics | Out of scope | Complexity |

---

## Out of Scope: Platforms

| Platform | Status | Reason |
|----------|--------|--------|
| Web (WASM) | Out of scope | Native first |
| Mobile | Out of scope | Desktop first |
| Console | Out of scope | Desktop first |

**MVP platform:** Desktop native only

---

## Out of Scope: Languages

| Language | Status | Reason |
|----------|--------|--------|
| C bindings | Out of scope | Rust only |
| C++ bindings | Out of scope | Rust only |
| Python bindings | Out of scope | Rust only |
| Lua scripting | Out of scope | Rust only |

**MVP language:** Rust only

---

## Out of Scope: Engines

| Engine | Status | Reason |
|--------|--------|--------|
| Bevy | Out of scope | ENGENE only |
| Unity | Out of scope | ENGENE only |
| Unreal | Out of scope | ENGENE only |
| Godot | Out of scope | ENGENE only |

**MVP engine:** ENGENE only

---

## Out of Scope: Optimization

| Optimization | Status | Reason |
|--------------|--------|--------|
| SIMD | Out of scope | Validate first |
| GPU compute | Out of scope | Validate first |
| Cache optimization | Out of scope | Validate first |
| Memory pooling | Out of scope | Validate first |
| Lock-free structures | Out of scope | Validate first |

**MVP goal:** Validate, not optimize.

---

## Out of Scope: Tooling

| Tool | Status | Reason |
|------|--------|--------|
| Profiler integration | Out of scope | Later |
| Debugger integration | Out of scope | Later |
| Editor plugins | Out of scope | Later |
| REPL | Out of scope | Later |
| Hot reload | Out of scope | Later |

---

## Out of Scope: Testing

| Testing | Status | Reason |
|---------|--------|--------|
| Fuzzing | Out of scope | Later |
| Mutation testing | Out of scope | Later |
| Property testing | Out of scope | Later |
| Visual regression | Out of scope | Later |
| Performance regression | Minimal | Baseline only |

---

## Out of Scope: Documentation

| Documentation | Status | Reason |
|---------------|--------|--------|
| Tutorial | Out of scope | After MVP |
| Examples | Minimal | One per subsystem |
| API docs | Minimal | Inline only |
| Architecture diagrams | Out of scope | Text only |
| Video tutorials | Out of scope | Not needed |

---

## Out of Scope: Process

| Process | Status | Reason |
|---------|--------|--------|
| Formal verification | Out of scope | Later |
| Security audit | Out of scope | Later |
| Performance audit | Out of scope | Later |
| Third-party review | Out of scope | Later |
| Beta testing | Out of scope | Later |

---

## Scope Violation Detection

### Code Review

| Check | Question |
|-------|----------|
| Subsystem ID | Is ECR_03, 05, 06, 07, 09, or 10 being touched? |
| Feature | Is feature in out-of-scope list? |
| Platform | Is code for non-desktop platform? |
| Language | Are bindings being added? |

### CI Check

| Check | Enforcement |
|-------|-------------|
| File paths | Warn on excluded subsystem files |
| Feature flags | Block new features not in scope |
| Platform code | Block non-desktop platform code |

---

## Scope Addition Process

### To Add Out-of-Scope Item

1. Write proposal
2. Justify need
3. Technical Lead approval
4. Update this document
5. Update FIRST_VERTICAL_SLICE_LOCK

### Required Approvals

| Addition Type | Approval Required |
|---------------|-------------------|
| New subsystem | Technical Lead + Architecture Board |
| New feature | Technical Lead + 2 Senior |
| New platform | Technical Lead |
| New language | Technical Lead |

---

## Anti-Creep Rules

### Rule 1: Check Before Implementing

**Statement:** Check this document before starting work.

**Violation:** Implementing out-of-scope feature.

**Prevention:** Code review checklist.

---

### Rule 2: Explicit Addition Required

**Statement:** No implicit scope additions.

**Violation:** Feature added without updating scope.

**Prevention:** Scope audit.

---

### Rule 3: Justification Required

**Statement:** Every addition must be justified.

**Violation:** Addition without written justification.

**Prevention:** Change control process.

---

## Document Status

| Section | Completion |
|---------|------------|
| Subsystems | 100% |
| Features | 100% |
| Platforms | 100% |
| Languages | 100% |
| Engines | 100% |
| Optimization | 100% |
| Tooling | 100% |
| Testing | 100% |
| Documentation | 100% |
| Process | 100% |

**Overall: 100%** — Out of Scope canonical
