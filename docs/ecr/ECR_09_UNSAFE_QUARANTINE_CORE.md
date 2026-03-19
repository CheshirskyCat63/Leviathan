# ECR_09_UNSAFE_QUARANTINE_CORE

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Limit unsafe to exactly where it is justified, auditable, and bounded.

---

## Non-Goal

- Does NOT demonize unsafe
- Does NOT allow unsafe in user-facing APIs
- Does NOT permit "just a little unsafe in gameplay"
- Does NOT eliminate unsafe entirely

---

## Scope

### In Scope

- Unsafe zone definition
- Unsafe audit process
- Unsafe documentation requirements
- Unsafe CI enforcement
- Unsafe review checklist

### Out of Scope

- Safe abstractions (other layers)
- Runtime behavior (unsafe is compile-time concern)
- External crate unsafe (not our control)

---

## Runtime Position

```
Unsafe Zones → Safe Wrappers → Public API
```

Position: **Deepest layer, kernel only**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Define whitelist | Allowed unsafe modules |
| Enforce boundaries | Linting, CI checks |
| Require documentation | Safety invariants documented |

---

## Runtime Role

| Role | Description |
|------|-------------|
| None | Unsafe is compile-time concern |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| Unsafe usage | Code | unsafe blocks/functions |
| Safety invariants | Doc | Documented assumptions |
| Module boundaries | Architecture | Whitelisted zones |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| Unsafe whitelist | List | Allowed modules |
| Audit report | Report | Unsafe inventory |
| CI pass/fail | Status | Enforcement result |

---

## Core Data Model

### Allowed Unsafe Zones

| Zone | Reason | Risk Level |
|------|--------|------------|
| Packed storage internals | Memory layout control | High |
| Iterator kernels | Performance critical | Medium |
| Lock-free queue internals | Atomics, no std sync | High |
| Allocator wrappers | Allocator interface | Medium |
| Executor atomics paths | Performance critical | Medium |
| SIMD kernels | Vectorization | Low |

### Forbidden Unsafe Zones

| Zone | Reason |
|------|--------|
| Game logic | Not justified |
| SDK code | User-facing |
| User-facing APIs | Safety boundary |
| High-level orchestration | Not performance critical |
| Any code with safe alternative | Unnecessary |

### Unsafe Documentation Requirements

Every unsafe block must document:

```
// SAFETY: <invariant that makes this safe>
// 
// Preconditions:
// - <what must be true before>
//
// Invariants maintained:
// - <what is guaranteed after>
//
// Why unsafe is required:
// - <justification>
```

### Unsafe Audit Checklist

| Check | Description |
|-------|-------------|
| Module whitelisted | Is module in allowed list? |
| Invariants documented | Are safety invariants written? |
| Preconditions clear | Are preconditions explicit? |
| No safe alternative | Is unsafe truly required? |
| Blast radius bounded | Is impact contained? |
| Review completed | Has second reviewer approved? |

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | Deepest internals only |
| Does NOT touch | User code, APIs |
| Direction | Unsafe kernel → Safe wrapper → API |

**Boundary Rule:** Unsafe is encapsulated. No leak to public API.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| Module whitelist | Config | Allowed unsafe modules |
| Audit log | Process | Review history |
| Invariant docs | Code | Safety documentation |

---

## Performance Model

### Unsafe Justification

| Use Case | Unsafe Required? | Justification |
|----------|------------------|---------------|
| Tight loops | Yes | Performance critical |
| Storage packing | Yes | Memory layout control |
| Atomics | Yes | Lock-free structures |
| SIMD | Yes | Vectorization |
| Convenience | No | Use safe alternative |

### Cost of Safe Wrapper

| Aspect | Cost |
|--------|------|
| Abstraction | Zero-cost (inline) |
| Bounds check | < 1ns (predictable) |
| Lifetime check | Compile-time |

**Principle:** Safe wrapper is zero-cost abstraction.

---

## Safety Model

### Safety Guarantee

| Guarantee | Scope |
|-----------|-------|
| Safe API | All public APIs are safe |
| Encapsulated unsafe | Unsafe in whitelisted modules only |
| Audited invariants | All unsafe reviewed |
| Bounded blast radius | Unsafe impact contained |

### Blast Radius

| Unsafe Zone | Blast Radius |
|-------------|--------------|
| Storage internals | Storage corruption |
| Iterator kernels | Iterator invalidation |
| Lock-free queues | Queue corruption |
| Allocator | Memory corruption |
| Executor | Thread safety |

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Unsafe outside whitelist | Compile-time | Build fail |
| Missing invariant doc | CI | Build fail |
| Invariant violation | Runtime | Undefined behavior (unavoidable) |
| Unsafe leak to API | Code review | Reject PR |

---

## Forbidden Patterns

### Pattern 1: Random Unsafe Outside Quarantine

```
FORBIDDEN:
// In game logic
fn process_entity(entity: &mut Entity) {
    unsafe {
        // Random unsafe for convenience
    }
}
```

**Reason:** Not in whitelisted zone.

**Alternative:** Use safe API.

---

### Pattern 2: Undocumented Unsafe Invariants

```
FORBIDDEN:
unsafe fn internal_access() {
    // No SAFETY comment
}
```

**Reason:** Invariants not documented.

**Alternative:** Document all invariants.

---

### Pattern 3: Safe Wrapper That Lies

```
FORBIDDEN:
pub fn safe_access() -> &T {
    unsafe {
        // Returns reference to potentially invalid data
    }
}
```

**Reason:** Safe wrapper must actually be safe.

**Alternative:** Ensure invariants hold.

---

### Pattern 4: "Temporary" Unsafe Without Policy

```
FORBIDDEN:
unsafe fn temporary() {
    // TODO: Make this safe later
}
```

**Reason:** No plan, no invariant, no audit.

**Alternative:** Proper unsafe with documentation.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Unsafe whitelist | Required | Allowed modules |
| Policy document | Required | This document |
| CI enforcement | Required | Build fail on violation |
| Audit checklist | Required | Review process |

### Deferred Features

| Feature | Reason |
|---------|--------|
| Runtime invariant checking | Performance cost |
| Formal verification | Overkill |
| Unsafe static analysis | Separate tool |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Advanced invariant checking | Tooling effort |
| Formal proof of safety | Research |
| Cross-crate unsafe tracking | Infrastructure |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Unsafe count bounded | Finite, explainable |
| No unsafe creep | Count stable or decreasing |
| Clear review surface | All unsafe audited |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Unsafe site count | Number of unsafe blocks/functions |
| Whitelisted module count | Allowed unsafe modules |
| Undocumented unsafe count | Missing safety comments |
| Audit coverage | % of unsafe reviewed |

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

**Overall: 100%** — Unsafe Quarantine Core canonical
