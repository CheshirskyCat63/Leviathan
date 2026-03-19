# ECR_10_ARCHITECTURE_LAW_CHECKER

**Document Type:** Canonical Subsystem Specification
**Status:** Required
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Systems Architects, Engine Developers

---

## Purpose

Automatically verify architectural laws as part of build/CI, not as afterthought.

---

## Non-Goal

- Does NOT become full theorem prover
- Does NOT replace code review
- Does NOT do runtime reflection police
- Does NOT enforce style preferences

---

## Scope

### In Scope

- Dependency direction checking
- Forbidden module edge detection
- Domain access verification
- Phase violation detection
- Boundary violation detection
- Contract violation detection

### Out of Scope

- Code style
- Performance analysis
- Runtime behavior
- Business logic correctness

---

## Runtime Position

```
Code → Law Checker → Build/CI
```

Position: **Build-time validation layer**

---

## Compile-Time Role

| Role | Description |
|------|-------------|
| Check dependencies | Verify allowed edges |
| Check metadata | Verify contract compliance |
| Check boundaries | Verify layer separation |
| Generate reports | Violation inventory |

---

## Runtime Role

| Role | Description |
|------|-------------|
| None | Law checker is compile-time only |

---

## Inputs

| Input | Type | Description |
|-------|------|-------------|
| Module graph | Code | Import/dependency edges |
| Contract metadata | Generated | System descriptors |
| Architecture config | Config | Allowed edges, boundaries |
| Source code | Code | For static analysis |

---

## Outputs

| Output | Type | Description |
|--------|------|-------------|
| Pass/fail | Status | Build result |
| Violation report | Report | Detected violations |
| Dependency graph | Graph | Visual representation |
| Metrics | Metrics | Law compliance stats |

---

## Core Data Model

### Architecture Laws

| Law | Description | Severity |
|-----|-------------|----------|
| DEP-01 | Dependency direction must follow layer hierarchy | Error |
| DEP-02 | No circular dependencies | Error |
| DOM-01 | No cross-domain access without contract | Error |
| DOM-02 | No domain truth theft | Error |
| PHASE-01 | No render-only mutation from simulation | Error |
| PHASE-02 | Phase ordering must be respected | Error |
| BOUNDARY-01 | No SDK↔engine boundary violation | Error |
| BOUNDARY-02 | No direct storage internals from game layer | Error |
| CONTRACT-01 | All systems must have contracts | Warning |
| CONTRACT-02 | Access must match contract | Error |

### Dependency Graph

```
DependencyGraph {
    modules: Map<ModuleId, Module>,
    edges: Set<Edge>,
}

Module {
    id: ModuleId,
    layer: Layer,
    domain: Domain,
    imports: Set<ModuleId>,
}

Edge {
    from: ModuleId,
    to: ModuleId,
    allowed: bool,
    reason: Option<String>,
}
```

### Allowed Dependency Edges

| From Layer | To Layer | Allowed |
|------------|----------|---------|
| Game | SDK | Yes |
| Game | Engine | No |
| Game | Storage | No |
| SDK | Engine | Yes (via contract) |
| SDK | Storage | No |
| Engine | Storage | Yes |
| Storage | Engine | No |

### Domain Access Rules

| Domain | Can Access | Cannot Access |
|--------|------------|---------------|
| Physics | Physics storage | Render, AI storage |
| Render | Render storage | Physics, AI storage |
| AI | AI storage | Physics, Render storage |
| Game | All (via contract) | Direct storage |

---

## Engine Penetration Boundary

| Boundary | Description |
|----------|-------------|
| Touches | Module metadata, import graph |
| Does NOT touch | Runtime, world, storage |
| Direction | Code → Checker → Report |

**Boundary Rule:** Checker is pure static analysis.

---

## Required Metadata

| Metadata | Source | Description |
|----------|--------|-------------|
| Module registry | Code | All modules |
| Layer definitions | Config | Layer hierarchy |
| Domain definitions | Config | Domain boundaries |
| Allowed edges | Config | Permitted dependencies |

---

## Performance Model

### Analysis Cost

| Aspect | Cost |
|--------|------|
| Module graph build | O(M + E) |
| Dependency check | O(E) |
| Cycle detection | O(M + E) |
| Total | O(M + E) |

Where M = modules, E = edges.

### CI Impact

| Project Size | Check Time |
|--------------|------------|
| Small (< 100 modules) | < 1s |
| Medium (< 1000 modules) | < 10s |
| Large (< 10000 modules) | < 60s |

---

## Safety Model

| Aspect | Impact |
|--------|--------|
| Memory safety | No direct impact |
| Thread safety | No direct impact |
| Architecture safety | Critical - prevents structural decay |

**Safety Rule:** Laws must be enforced, not just documented.

---

## Failure Modes

| Failure | Detection | Recovery |
|---------|-----------|----------|
| Violation detected | Build-time | Build fail |
| Config invalid | Build-time | Build fail |
| Module unknown | Build-time | Warn, skip |
| Circular dependency | Build-time | Build fail |

---

## Forbidden Patterns

### Pattern 1: Laws Documented But Not Enforced

```
FORBIDDEN:
// docs/laws.md says "No game → engine access"
// But no CI check, code violates it
```

**Reason:** Documentation without enforcement is useless.

**Alternative:** Enforce in CI.

---

### Pattern 2: Silent Waiver Culture

```
FORBIDDEN:
// allow(DEP-01)  // We know better
use engine::internal;
```

**Reason:** Waivers should be explicit, time-limited, reviewed.

**Alternative:** Explicit waiver with justification, expiry.

---

### Pattern 3: Law Checker Depends on Engine Internals

```
FORBIDDEN:
impl LawChecker {
    fn check(&self) {
        use engine::get_module_info();  // Checker depends on engine
    }
}
```

**Reason:** Checker must be independent.

**Alternative:** Checker uses own metadata.

---

### Pattern 4: Mutable Exception Lists Without Versioning

```
FORBIDDEN:
static EXCEPTIONS: Vec<ModuleId> = vec![...];  // No tracking
```

**Reason:** Exceptions grow without oversight.

**Alternative:** Versioned, reviewed exception list.

---

## MVP

### Required Features

| Feature | Priority | Description |
|---------|----------|-------------|
| Dependency graph check | Required | Verify allowed edges |
| Allowed graph config | Required | Configure rules |
| CI fail on violations | Required | Enforce in CI |
| Contract-level checks | Required | Access pattern validation |

### Deferred Features

| Feature | Reason |
|---------|--------|
| Custom law DSL | Complexity |
| Live monitoring | Not needed |
| Historical tracking | Infrastructure |

---

## Deferred Work

| Work | Reason |
|------|--------|
| Advanced static analysis | Tooling effort |
| Law versioning | Process maturity |
| Waiver management | Process infrastructure |

---

## Success Criteria

| Criterion | Measurement |
|-----------|-------------|
| Forbidden dependencies caught | Automatic detection |
| Architecture drift slowed | Violations decreasing |
| Onboarding easier | Executable rules |

---

## Metrics

| Metric | Description |
|--------|-------------|
| Violations caught | Count of detected violations |
| Regression recurrence | Re-introduced violations |
| Time-to-detect drift | Latency from introduction to detection |
| Dependency graph stability | Edge churn rate |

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

**Overall: 100%** — Architecture Law Checker canonical
