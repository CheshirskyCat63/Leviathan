# LEVIATHAN_DOC_CONSISTENCY_AUDIT

**Document Type:** Canonical Architecture Specification
**Status:** Required
**Version:** 0.1.0
**Classification:** Internal / Critical
**Audience:** Senior Systems Engineers, Documentation Leads

---

## Purpose

Audit all canonical documents for contradictions, inconsistencies, and conflicts. This document identifies and documents all discovered conflicts with resolution recommendations.

---

## AUDIT SCOPE

**Documents Audited:** 24 canonical documents

**Categories Checked:**
- Token Model Consistency
- Lifecycle Model Consistency
- Memory Model Consistency
- Adapter Boundary Consistency
- Performance Budget Consistency
- Naming Consistency
- Dependency Model Consistency

---

## CONFLICT CATEGORY 1: TOKEN MODEL

### CONFLICT TM-01: Root Trigger Definition

**Documents Involved:**
- LEVIATHAN_05_LANGUAGE_MODEL.md
- LEVIATHAN_06_SHELL_AND_HINTS.md
- LEVIATHAN_GOLDEN_PATH_VAR_SET.md

**Conflict Description:**

| Document | Statement |
|----------|-----------|
| LANGUAGE_MODEL | Root Trigger: `-` |
| SHELL_AND_HINTS | Token Types include `Trigger` as `-` |
| GOLDEN_PATH | Shows `-` as trigger consistently |

**Status:** CONSISTENT

**Resolution:** No action needed. All documents agree.

---

### CONFLICT TM-02: Token Types

**Documents Involved:**
- LEVIATHAN_05_LANGUAGE_MODEL.md
- LEVIATHAN_06_SHELL_AND_HINTS.md
- LEVIATHAN_LANGUAGE_SHELL_INTERNALS.md

**Conflict Description:**

| Document | Token Types |
|----------|-------------|
| LANGUAGE_MODEL | Trigger, Identifier, Dot, Integer, Float, String, Boolean, Path |
| SHELL_AND_HINTS | Trigger, Identifier, Dot, Integer, Float, String, Boolean, Space |
| INTERNALS | Not fully specified |

**Conflict:**
- LANGUAGE_MODEL includes `Path` token type
- SHELL_AND_HINTS includes `Space` token type
- Documents disagree on token set

**Severity:** MEDIUM

**Resolution Required:**
- Unify token type definitions
- Add both `Path` and `Space` to canonical token set
- Update LANGUAGE_MODEL to include `Space`
- Update SHELL_AND_HINTS to include `Path`

**Recommended Canonical Token Set:**
```
Token ::= Trigger | Identifier | Dot | Integer | Float | String | Boolean | Path | Space | EOF
```

---

### CONFLICT TM-03: Command Syntax Pattern

**Documents Involved:**
- LEVIATHAN_05_LANGUAGE_MODEL.md
- LEVIATHAN_APP_EXECUTION_DESIGN.md
- LEVIATHAN_GOLDEN_PATH_VAR_SET.md

**Conflict Description:**

| Document | Pattern |
|----------|---------|
| LANGUAGE_MODEL | `-app.object.action.value` |
| APP_EXECUTION | Shows `-var.seed.set.42` |
| GOLDEN_PATH | Shows `-var.seed.set.42` |

**Status:** CONSISTENT

**Resolution:** No action needed. All documents follow same pattern.

---

## CONFLICT CATEGORY 2: LIFECYCLE MODEL

### CONFLICT LC-01: Startup Phases

**Documents Involved:**
- LEVIATHAN_BINARY_RUNTIME_MODEL.md
- LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md
- LEVIATHAN_PLATFORM_STARTUP.md

**Conflict Description:**

| Document | Startup Phases | Timing |
|----------|----------------|--------|
| BINARY_RUNTIME | 6 phases: Early Init → Config → Core → Adapter → Shell → Ready | 0-200ms |
| MINIMAL_BOOTSTRAP | 5 phases: Process Load → Args → Core → Shell → Ready | 0-150ms |
| PLATFORM_STARTUP | 6 phases: Process → Args → Logging → Core → Shell → Apps | Not specified |

**Conflicts:**
1. BINARY_RUNTIME includes Adapter phase, MINIMAL_BOOTSTRAP does not
2. PLATFORM_STARTUP includes Logging phase, others do not
3. Phase naming inconsistent
4. Timing budgets differ

**Severity:** HIGH

**Resolution Required:**
- Unify startup phase model
- Agree on canonical phase list
- Standardize phase names
- Standardize timing budgets

**Recommended Canonical Startup Sequence:**
```
Phase 0: Process Load      (0-1ms)
Phase 1: Argument Parse    (1-5ms)
Phase 2: Logging Init      (5-10ms)
Phase 3: Core Init         (10-50ms)
Phase 4: Shell Init        (50-100ms)
Phase 5: App Registration  (100-150ms)
Phase 6: Ready             (150-200ms)
```

---

### CONFLICT LC-02: Shutdown Phases

**Documents Involved:**
- LEVIATHAN_BINARY_RUNTIME_MODEL.md
- LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md

**Conflict Description:**

| Document | Shutdown Phases |
|----------|-----------------|
| BINARY_RUNTIME | 5 phases: Stop Input → Flush → Shutdown Components → Cleanup → Exit |
| MINIMAL_BOOTSTRAP | Not specified |

**Severity:** LOW

**Resolution Required:**
- Add shutdown phases to MINIMAL_BOOTSTRAP
- Or reference BINARY_RUNTIME from MINIMAL_BOOTSTRAP

---

### CONFLICT LC-03: App Lifecycle

**Documents Involved:**
- LEVIATHAN_APP_EXECUTION_DESIGN.md
- LEVIATHAN_CROSS_APP_LAWS.md
- LEVIATHAN_ARCHITECTURE_DEEP.md

**Conflict Description:**

| Document | Lifecycle Phases |
|----------|------------------|
| APP_EXECUTION | invoke → resolve → prepare → execute → report → release |
| CROSS_APP_LAWS | Registration → Initialization → Active → Shutdown → Cleanup |
| ARCHITECTURE_DEEP | Not explicitly defined |

**Conflict:**
- APP_EXECUTION defines command execution lifecycle
- CROSS_APP_LAWS defines app state lifecycle
- These are different concepts but naming overlaps

**Severity:** MEDIUM

**Resolution Required:**
- Clarify distinction between:
  - App State Lifecycle (Registration → Init → Active → Shutdown → Cleanup)
  - Command Execution Lifecycle (Invoke → Resolve → Prepare → Execute → Report → Release)
- Add explicit section to ARCHITECTURE_DEEP defining both

---

## CONFLICT CATEGORY 3: MEMORY MODEL

### CONFLICT MM-01: Memory Budgets

**Documents Involved:**
- LEVIATHAN_07_PERF_BUDGET.md
- LEVIATHAN_BINARY_RUNTIME_MODEL.md
- LEVIATHAN_IMPLEMENTATION_RED_LINES.md
- LEVIATHAN_CROSS_APP_LAWS.md

**Conflict Description:**

| Document | Idle Budget | Active Budget | Maximum |
|----------|-------------|---------------|---------|
| PERF_BUDGET | < 1MB | < 5MB | < 20MB |
| BINARY_RUNTIME | Not specified | ~10MB | ~17MB |
| RED_LINES | Not specified | Not specified | < 10MB (FMB-01) |
| CROSS_APP_LAWS | Not specified | Not specified | Bounded only |

**Conflicts:**
1. PERF_BUDGET says idle < 1MB, but total< 20MB
2. BINARY_RUNTIME says total ~17MB
3. RED_LINES FMB-01 implies < 10MB for "healthy"
4. Numbers do not align

**Severity:** HIGH

**Resolution Required:**
- Establish single canonical memory budget
- All documents must reference same numbers

**Recommended Canonical Memory Budget:**
```
Idle:        < 5MB   (shell + hints + minimal state)
Normal:      < 10MB  (typical operation)
Heavy:       < 15MB  (tracing, benchmarking)
Maximum:     < 20MB  (hard limit, fail beyond)
```

---

### CONFLICT MM-02: Per-Component Memory Budgets

**Documents Involved:**
- LEVIATHAN_07_PERF_BUDGET.md
- LEVIATHAN_APP_EXECUTION_DESIGN.md

**Conflict Description:**

| Component | PERF_BUDGET | APP_EXECUTION |
|-----------|-------------|---------------|
| leviathan-shell | 100KB | Not specified |
| leviathan-hints | 500KB | Not specified |
| leviathan-storage | 500KB | 5MB for cache |
| leviathan-trace | 1MB | 10MB for buffer |

**Conflicts:**
- storage budget differs: 500KB vs 5MB
- trace budget differs: 1MB vs 10MB

**Severity:** HIGH

**Resolution Required:**
- APP_EXECUTION contains more specific per-app budgets
- PERF_BUDGET should be updated or reference APP_EXECUTION

**Resolution:**
- PERF_BUDGET defines platform-level budgets
- APP_EXECUTION defines app-specific budgets
- Add note to PERF_BUDGET that app budgets may exceed component budgets

---

### CONFLICT MM-03: Allocation Strategy

**Documents Involved:**
- LEVIATHAN_BINARY_RUNTIME_MODEL.md
- LEVIATHAN_IMPLEMENTATION_RED_LINES.md

**Conflict Description:**

| Document | Statement |
|----------|-----------|
| BINARY_RUNTIME | Shows arena, pool, storage allocators |
| RED_LINES | FMB-03 forbids heap allocation in fast path |

**Conflict:**
- Arena and pool are heap-based
- RED_LINES says no heap in fast path
- Unclear if arena/pool count as "heap"

**Severity:** MEDIUM

**Resolution Required:**
- Clarify what "heap allocation" means
- Arena/pool pre-allocation is acceptable
- Dynamic heap allocation during command is forbidden

**Resolution:**
```
"Heap allocation in fast path" means:
- System allocator calls (malloc/free) during command execution
- Does NOT mean:
  - Pre-allocated arenas
  - Pre-allocated pools
  - Bump allocation from arena
```

---

## CONFLICT CATEGORY 4: ADAPTER BOUNDARY

### CONFLICT AB-01: Adapter Initialization Timing

**Documents Involved:**
- LEVIATHAN_04_ADAPTER_BOUNDARY.md
- LEVIATHAN_BINARY_RUNTIME_MODEL.md
- LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md

**Conflict Description:**

| Document | Adapter Init Timing |
|----------|---------------------|
| ADAPTER_BOUNDARY | Not explicitly specified |
| BINARY_RUNTIME | Phase 4 (50-100ms), optional |
| MINIMAL_BOOTSTRAP | Not mentioned in bootstrap path |

**Conflict:**
- MINIMAL_BOOTSTRAP does not mention adapters at all
- BINARY_RUNTIME says adapters are optional phase
- Unclear if adapter is required for "healthy state"

**Severity:** MEDIUM

**Resolution Required:**
- Clarify that adapters are optional for healthy state
- Platform can be healthy without any adapter loaded
- Update MINIMAL_BOOTSTRAP to mention adapter as optional

---

### CONFLICT AB-02: Engine Type Leakage Definition

**Documents Involved:**
- LEVIATHAN_04_ADAPTER_BOUNDARY.md
- LEVIATHAN_CROSS_APP_LAWS.md
- LEVIATHAN_IMPLEMENTATION_RED_LINES.md

**Conflict Description:**

| Document | Definition |
|----------|------------|
| ADAPTER_BOUNDARY | Core never imports engine types |
| CROSS_APP_LAWS | Apps do not access engine directly |
| RED_LINES FAB-01 | Returning engine types from adapter methods |

**Conflict:**
- ADAPTER_BOUNDARY and CROSS_APP_LAWS focus on imports
- RED_LINES FAB-01 focuses on return types
- All agree on principle, but scope differs

**Severity:** LOW

**Resolution Required:**
- All three statements are complementary, not conflicting
- Add cross-reference between documents

---

## CONFLICT CATEGORY 5: PERFORMANCE BUDGET

### CONFLICT PB-01: Active Overhead Target

**Documents Involved:**
- LEVIATHAN_01_STEEL_LAWS.md
- LEVIATHAN_07_PERF_BUDGET.md
- LEVIATHAN_06_SHELL_AND_HINTS.md
- LEVIATHAN_IMPLEMENTATION_RED_LINES.md

**Conflict Description:**

| Document | Active Overhead |
|----------|-----------------|
| STEEL_LAWS | ≤ 1% |
| PERF_BUDGET | ≤ 1% (normal), ≤ 2% (heavy), ≤ 5% (stress) |
| SHELL_AND_HINTS | ≤ 1% |
| RED_LINES FPR-02 | Fast path < 5ms |

**Conflicts:**
- STEEL_LAWS and SHELL_AND_HINTS say ≤ 1%
- PERF_BUDGET has tiered targets
- RED_LINES uses latency instead of CPU percentage

**Severity:** MEDIUM

**Resolution Required:**
- Clarify that ≤ 1% is for "normal use"
- Heavy and stress use have higher budgets
- Latency and CPU% are different metrics

**Resolution:**
```
Active Overhead (CPU):
- Normal use (5 cmd/sec):  ≤ 1%
- Heavy use (20 cmd/sec):  ≤ 2%
- Stress (100 cmd/sec):    ≤ 5%

Fast Path Latency:
- All commands:            < 5ms
```

---

### CONFLICT PB-02: Hint Latency Budget

**Documents Involved:**
- LEVIATHAN_07_PERF_BUDGET.md
- LEVIATHAN_06_SHELL_AND_HINTS.md
- LEVIATHAN_CROSS_APP_LAWS.md
- LEVIATHAN_IMPLEMENTATION_RED_LINES.md

**Conflict Description:**

| Document | Hint Budget |
|----------|-------------|
| PERF_BUDGET | Total 20ms target, 90ms max |
| SHELL_AND_HINTS | Generate 10ms, Render 5ms, Total< 50ms |
| CROSS_APP_LAWS | < 50ms |
| RED_LINES FHB-01 | < 50ms |

**Conflicts:**
- PERF_BUDGET says 20ms target, 90ms max
- SHELL_AND_HINTS implies 15ms (10+5), max not stated
- CROSS_APP_LAWS and RED_LINES say < 50ms

**Severity:** MEDIUM

**Resolution Required:**
- Establish single canonical hint latency budget

**Recommended Canonical Hint Budget:**
```
Context Analysis:    < 5ms
Hint Generation:     < 10ms
Popup Render:        < 5ms
Total Target:        < 20ms
Total Maximum:       < 50ms
```

---

### CONFLICT PB-03: Boot Time Budget

**Documents Involved:**
- LEVIATHAN_BINARY_RUNTIME_MODEL.md
- LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md
- LEVIATHAN_IMPLEMENTATION_RED_LINES.md

**Conflict Description:**

| Document | Boot Time |
|----------|-----------|
| BINARY_RUNTIME | 150-200ms total |
| MINIMAL_BOOTSTRAP | < 200ms to healthy state |
| RED_LINES FPR-01 | < 200ms |

**Status:** CONSISTENT

**Resolution:** No action needed. All documents agree on 200ms.

---

## CONFLICT CATEGORY 6: NAMING

### CONFLICT NM-01: App Names

**Documents Involved:**
- LEVIATHAN_02_PLATFORM_MAP.md
- LEVIATHAN_APP_EXECUTION_DESIGN.md
- LEVIATHAN_CROSS_APP_LAWS.md

**Conflict Description:**

All three documents list the same 10 apps:
1. init
2. contracts
3. schedule
4. storage
5. trace
6. bench
7. alloc
8. laws
9. determinism
10. bridge

**Status:** CONSISTENT

**Resolution:** No action needed.

---

### CONFLICT NM-02: Command Verb Naming

**Documents Involved:**
- LEVIATHAN_05_LANGUAGE_MODEL.md
- LEVIATHAN_APP_EXECUTION_DESIGN.md

**Conflict Description:**

| Document | Standard Verbs |
|----------|----------------|
| LANGUAGE_MODEL | set, get, run, list, find, delete, clear |
| APP_EXECUTION | Uses: set, get, run, status, start, stop, verify, list, delete, clear, export, reset |

**Conflict:**
- LANGUAGE_MODEL lists 7 standard verbs
- APP_EXECUTION uses additional verbs not in standard list
- Unclear which verbs are "standard" vs "custom"

**Severity:** MEDIUM

**Resolution Required:**
- Establish canonical verb list
- Document which verbs are standard
- Document rules for custom verbs

**Recommended Canonical Verb List:**
```
Standard Verbs (all apps must support conceptually):
  get     - Retrieve value
  set     - Assign value
  run     - Execute operation
  list    - Enumerate items
  delete  - Remove item
  clear   - Remove all items
  status  - Query state

Common Verbs (many apps support):
  start   - Begin operation
  stop    - End operation
  verify  - Check validity
  export  - Output data
  reset   - Return to default

Custom Verbs (app-specific):
  Must be documented
  Must follow naming rules
```

---

## CONFLICT CATEGORY 7: DEPENDENCY MODEL

### CONFLICT DP-01: App Dependencies

**Documents Involved:**
- LEVIATHAN_02_PLATFORM_MAP.md
- LEVIATHAN_DEPENDENCY_MODEL.md
- LEVIATHAN_CROSS_APP_LAWS.md

**Conflict Description:**

| Document | App Dependency Rule |
|----------|---------------------|
| PLATFORM_MAP | Apps depend on core, protocol, config |
| DEPENDENCY_MODEL | Apps depend only on core crates |
| CROSS_APP_LAWS | Apps depend only on core, protocol, config |

**Status:** CONSISTENT

**Resolution:** No action needed. All agree apps depend on core crates only.

---

### CONFLICT DP-02: Core Crate List

**Documents Involved:**
- LEVIATHAN_02_PLATFORM_MAP.md
- LEVIATHAN_ARCHITECTURE_DEEP.md

**Conflict Description:**

| PLATFORM_MAP | ARCHITECTURE_DEEP |
|--------------|-------------------|
| core, protocol, config, cli, macros, shell, hints, router, memory, engine-binding | Shows same crates in layer diagram |

**Status:** CONSISTENT

**Resolution:** No action needed.

---

## CONFLICT SUMMARY

### By Severity

| Severity | Count | Conflicts |
|----------|-------|-----------|
| HIGH | 2 | LC-01 (Startup Phases), MM-01 (Memory Budgets) |
| MEDIUM | 7 | TM-02 (Token Types), LC-03 (App Lifecycle), MM-02 (Per-Component Memory), MM-03 (Allocation Strategy), AB-01 (Adapter Timing), PB-01 (Active Overhead), PB-02 (Hint Latency), NM-02 (Verb Naming) |
| LOW | 2 | LC-02 (Shutdown Phases), AB-02 (Engine Leakage) |

### By Category

| Category | Conflicts | Severity |
|----------|-----------|----------|
| Token Model | 1 | MEDIUM |
| Lifecycle Model | 3 | HIGH, MEDIUM, LOW |
| Memory Model | 3 | HIGH, HIGH, MEDIUM |
| Adapter Boundary | 2 | MEDIUM, LOW |
| Performance Budget | 3 | MEDIUM, MEDIUM, CONSISTENT |
| Naming | 2 | CONSISTENT, MEDIUM |
| Dependency Model | 2 | CONSISTENT, CONSISTENT |

---

## RESOLUTION PRIORITY

### Priority 1: Immediate Resolution

These conflicts block implementation:

1. **MM-01: Memory Budgets** — Need single canonical budget
2. **LC-01: Startup Phases** — Need unified startup model

### Priority 2: Before First Implementation

These conflicts should be resolved before coding begins:

3. **TM-02: Token Types** — Need canonical token set
4. **MM-02: Per-Component Memory** — Need consistent app budgets
5. **PB-02: Hint Latency Budget** — Need single budget
6. **NM-02: Command Verb Naming** — Need canonical verb list

### Priority 3: During Implementation

These can be resolved as implementation progresses:

7. **LC-03: App Lifecycle** — Clarify terminology
8. **MM-03: Allocation Strategy** — Clarify "heap" definition
9. **AB-01: Adapter Timing** — Document optional nature
10. **PB-01: Active Overhead** — Clarify tiered targets

### Priority 4: Documentation Cleanup

These are minor and can be fixed incrementally:

11. **LC-02: Shutdown Phases** — Add to MINIMAL_BOOTSTRAP
12. **AB-02: Engine Leakage** — Add cross-references

---

## RESOLUTION ACTIONS

### Action 1: Create LEVIATHAN_VOCABULARY_FREEZE.md

**Purpose:** Freeze token types, verb list, and naming conventions

**Resolves:** TM-02, NM-02

---

### Action 2: Update LEVIATHAN_07_PERF_BUDGET.md

**Purpose:** Establish canonical memory and latency budgets

**Resolves:** MM-01, MM-02, PB-01, PB-02

**Changes:**
- Add canonical memory budget table
- Clarify tiered overhead targets
- Unify hint latency budget

---

### Action 3: Update LEVIATHAN_BINARY_RUNTIME_MODEL.md

**Purpose:** Establish canonical startup sequence

**Resolves:** LC-01, LC-02

**Changes:**
- Unify phase names with MINIMAL_BOOTSTRAP
- Add canonical timing table
- Reference from MINIMAL_BOOTSTRAP

---

### Action 4: Update LEVIATHAN_MINIMAL_BOOTSTRAP_PATH.md

**Purpose:** Reference canonical startup and add shutdown

**Resolves:** LC-01, LC-02

**Changes:**
- Reference BINARY_RUNTIME for detailed phases
- Add shutdown phases section

---

### Action 5: Create LEVIATHAN_FIRST_PERF_VERIFICATION.md

**Purpose:** Define how to measure and verify budgets

**Resolves:** MM-01, MM-02, PB-01, PB-02 (verification)

---

## DOCUMENT STATUS

| Section | Completion | Notes |
|---------|------------|-------|
| Conflict Discovery | 30% | 12 conflicts identified |
| Conflict Analysis | 30% | All conflicts analyzed |
| Resolution Plan | 30% | Actions defined |
| Priority Assignment | 30% | Priorities set |

**Overall: 30%** — Audit complete, resolutions pending
