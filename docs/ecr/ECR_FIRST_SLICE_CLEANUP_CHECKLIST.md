# ECR_FIRST_SLICE_CLEANUP_CHECKLIST

**Document Type:** Governance Checklist
**Status:** Canonical
**Version:** 1.0.0
**Date:** 2025-01-18
**Classification:** Internal / Critical
**Audience:** Technical Leads, Engineers

---

## Purpose

Identify and classify temporary artifacts, demo-only code, and accidental API surface before Wave 2.

---

## Canonical API Surface

### Frozen Crates (Production)

| Crate | Status | Notes |
|-------|--------|-------|
| `engene-runtime-contract` | ✅ Frozen | Core contract types |
| `engene-scheduler` | ✅ Frozen | Schedule builder |
| `engene-telemetry` | ✅ Frozen | Timing infrastructure |

### Prototype Crates (Demo)

| Crate | Status | Notes |
|-------|--------|-------|
| `engene-world` | ⚠️ Prototype | Toy world, not production |

---

## Public Type Audit

### engene-runtime-contract

| Type | Visibility | Status | Action |
|------|------------|--------|--------|
| `SystemId` | `pub` | ✅ Frozen | Keep |
| `Phase` | `pub` | ✅ Frozen | Keep |
| `AccessKind` | `pub` | ✅ Frozen | Keep |
| `AccessDescriptor` | `pub` | ✅ Frozen | Keep |
| `SystemDescriptor` | `pub` | ✅ Frozen | Keep |
| `SystemRegistry` | `pub` | ✅ Frozen | Keep |
| `RegistryBuilder` | `pub` | ✅ Frozen | Keep |
| `RegistryError` | `pub` | ✅ Frozen | Keep |

**Verdict:** All types are intentional public API. No cleanup needed.

---

### engene-scheduler

| Type | Visibility | Status | Action |
|------|------------|--------|--------|
| `ScheduleBatch` | `pub` | ✅ Frozen | Keep |
| `SchedulePlan` | `pub` | ✅ Frozen | Keep |
| `PhaseGroup` | `pub` | ✅ Frozen | Keep |
| `ScheduleBuilder` | `pub` | ✅ Frozen | Keep |
| `conflicts` | `pub` | ✅ Frozen | Keep |

**Verdict:** All types are intentional public API. No cleanup needed.

---

### engene-telemetry

| Type | Visibility | Status | Action |
|------|------------|--------|--------|
| `TelemetryScope` | `pub` | ✅ Frozen | Keep |
| `SystemTimingRecord` | `pub` | ✅ Frozen | Keep |
| `BatchTimingRecord` | `pub` | ✅ Frozen | Keep |
| `TelemetryCollector` | `pub` | ✅ Frozen | Keep |
| `TelemetryReport` | `pub` | ✅ Frozen | Keep |
| `execute_plan_noop` | `pub` | ⚠️ Demo | Document as demo |
| `execute_plan_with_demo_systems` | `pub` | ⚠️ Demo | Document as demo |
| `DemoSystemFn` | `pub` | ⚠️ Demo | Document as demo |
| `dump_plan` | `pub` | ✅ Frozen | Keep |
| `dump_timings` | `pub` | ✅ Frozen | Keep |

**Action Required:**
- [ ] Add `#[doc = "Demo-only: Not for production use"]` to demo functions
- [ ] Consider moving demo functions to separate module

---

### engene-world (Prototype)

| Type | Visibility | Status | Action |
|------|------------|--------|--------|
| `ToyWorld` | `pub` | ⚠️ Prototype | Document as prototype |
| `WorldError` | `pub` | ⚠️ Prototype | Document as prototype |
| `ReadStorage` | `pub` | ⚠️ Prototype | Document as prototype |
| `WriteStorage` | `pub` | ⚠️ Prototype | Document as prototype |
| `ViewBuilder` | `pub` | ⚠️ Prototype | Document as prototype |
| `ViewBuildError` | `pub` | ⚠️ Prototype | Document as prototype |
| `NarrowView` | `pub` | ⚠️ Prototype | Document as prototype |
| `PhysicsView` | `pub` | ⚠️ Demo | Document as demo-only |
| `CollisionView` | `pub` | ⚠️ Demo | Document as demo-only |
| `Position` | `pub` | ⚠️ Demo | Document as demo-only |
| `Velocity` | `pub` | ⚠️ Demo | Document as demo-only |
| `CollisionCache` | `pub` | ⚠️ Demo | Document as demo-only |

**Action Required:**
- [ ] Add `#[doc = "Prototype: For MVP proof only"]` to all types
- [ ] Add `#[doc = "Demo-only: Example view type"]` to PhysicsView/CollisionView
- [ ] Consider moving demo types to `demo` module
- [ ] Mark crate as prototype in crate-level docs

---

## Demo-Only Artifacts

### engene-world/src/demo.rs

**Status:** ⚠️ Demo-only

**Contents:**
- `Position` component
- `Velocity` component
- `CollisionCache` component

**Action:**
- [ ] Add module-level doc: `//! Demo components for prototype validation`
- [ ] Add type-level doc to each: `/// Demo-only: Not for production`

---

### engene-world/src/view.rs (Typed Views)

**Status:** ⚠️ Demo-only

**Contents:**
- `PhysicsView` - Hand-written typed view
- `CollisionView` - Hand-written typed view

**Rationale:** These demonstrate the pattern but are not generated.

**Action:**
- [ ] Add doc: `/// Demo-only: Example of typed view pattern`
- [ ] Note that production will use macro-generated views

---

### engene-telemetry/src/executor.rs

**Status:** ⚠️ Demo-only

**Contents:**
- `execute_plan_noop` - No-op execution shim
- `execute_plan_with_demo_systems` - Demo execution
- `DemoSystemFn` - Function pointer type

**Rationale:** These are for testing, not production execution.

**Action:**
- [ ] Add module-level doc: `//! Execution shim for demo and testing`
- [ ] Add function-level doc: `/// Demo-only: Not for production execution`

---

## Temporary Modules

### None Identified

All modules serve the MVP purpose. No purely temporary modules.

---

## Public/Private Boundaries

### Check: Are there accidental pub items?

| Crate | Audit Result | Issues |
|-------|--------------|--------|
| engene-runtime-contract | ✅ Clean | All pub items are intentional |
| engene-scheduler | ✅ Clean | All pub items are intentional |
| engene-telemetry | ✅ Clean | All pub items are intentional |
| engene-world | ✅ Clean | All pub items are intentional |

**Verdict:** No accidental public exposure.

---

## Test-Only Helpers

### Integration Test Files

| File | Status | Action |
|------|--------|--------|
| `leviathan-macros/tests/system_tests.rs` | ✅ Appropriate | Keep in tests/ |
| `engene-world/tests/integration_tests.rs` | ✅ Appropriate | Keep in tests/ |

**Verdict:** Test helpers are appropriately scoped to test modules.

---

## Deferred Items Not Accidentally Started

### Check: Have any deferred items been partially implemented?

| Deferred Item | Status | Evidence |
|---------------|--------|----------|
| Query Planner (ECR_03) | ✅ Not started | No planner code exists |
| Alloc Guard (ECR_05) | ✅ Not started | No alloc tracking |
| Layout Policy (ECR_06) | ✅ Not started | No layout code |
| Deterministic Mode (ECR_07) | ✅ Not started | No deterministic hooks |
| Unsafe Quarantine (ECR_09) | ✅ Not started | No quarantine code |
| Arch Checker (ECR_10) | ✅ Not started | No checker code |
| Worker Pool | ✅ Not started | No threading code |
| Real Engine Adapter | ✅ Not started | No adapter code |

**Verdict:** No scope creep. All deferred items remain deferred.

---

## Duplicate Code Check

### Potential Duplicates

| Location 1 | Location 2 | Issue | Action |
|------------|------------|-------|--------|
| None found | N/A | N/A | No action needed |

**Verdict:** No significant code duplication.

---

## Documentation Gaps

### Crate-Level Docs

| Crate | Has Crate Docs | Action |
|-------|----------------|--------|
| engene-runtime-contract | ✅ Yes | None |
| engene-scheduler | ✅ Yes | None |
| engene-telemetry | ✅ Yes | None |
| engene-world | ✅ Yes | None |

**Verdict:** All crates have crate-level documentation.

---

## Cleanup Actions Summary

### High Priority

| Action | Crate | Item | Status |
|--------|-------|------|--------|
| Mark demo functions | engene-telemetry | executor functions | ⬜ Pending |
| Mark demo types | engene-world | PhysicsView, CollisionView | ⬜ Pending |
| Mark demo components | engene-world | Position, Velocity, CollisionCache | ⬜ Pending |
| Mark prototype crate | engene-world | Crate-level docs | ⬜ Pending |

### Medium Priority

| Action | Crate | Item | Status |
|--------|-------|------|--------|
| Consider demo module | engene-world | Move demo types | ⬜ Optional |
| Consider demo module | engene-telemetry | Move demo functions | ⬜ Optional |

### Low Priority

| Action | Crate | Item | Status |
|--------|-------|------|--------|
| Add more inline docs | All | Various | ⬜ Nice to have |

---

## Items NOT to Clean Up

### Keep As-Is

| Item | Reason |
|------|--------|
| All frozen types | Production API |
| All test modules | Appropriately scoped |
| All error types | Production API |
| Text dump functions | Production API |

---

## Verification Checklist

Before Wave 2, verify:

- [ ] All demo types marked with `#[doc = "Demo-only"]`
- [ ] All prototype types marked with `#[doc = "Prototype"]`
- [ ] Crate-level docs updated for engene-world
- [ ] No accidental pub items
- [ ] No deferred items accidentally started
- [ ] No duplicate code
- [ ] All tests still pass

---

## Sign-Off

**Cleanup Status:** ⬜ Pending review

**Recommended Actions:**
1. Add demo/prototype markers to docs
2. Re-run tests after doc changes
3. Proceed to surface freeze

---

## Document Status

| Section | Completion |
|---------|------------|
| API Surface Audit | 100% |
| Demo-Only Artifacts | 100% |
| Public/Private Boundaries | 100% |
| Deferred Items Check | 100% |
| Cleanup Actions | 100% |

**Overall: 100%** — Cleanup checklist ready for execution
