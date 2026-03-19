# FIRST_SLICE_SUCCESS_CRITERIA

**Document Type:** Governance Specification
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Technical Leads, QA

---

## Purpose

Define how to measure success of first vertical slice. Binary pass/fail criteria.

---

## Canonical Reference

This document aligns with:
- [FIRST_VERTICAL_SLICE_LOCK.md](FIRST_VERTICAL_SLICE_LOCK.md)
- [ECR_MVP_BOUNDARY.md](../ecr/ECR_MVP_BOUNDARY.md)

---

## Success Criteria

### Technical Criteria

| ID | Criterion | Target | Verification |
|----|-----------|--------|--------------|
| T1 | Contract coverage | 100% hot systems | Automated |
| T2 | View migration | 100% hot systems | Code review |
| T3 | Parallel occupancy | > 50% | Telemetry |
| T4 | Telemetry coverage | 100% systems | Automated |
| T5 | Performance | No > 5% regression | Benchmark |
| T6 | Stability | 0 crashes in 1 hour | Stress test |

---

### Quality Criteria

| ID | Criterion | Target | Verification |
|----|-----------|--------|--------------|
| Q1 | Test coverage | > 80% lines | Automated |
| Q2 | Documentation | 100% required docs | Manual |
| Q3 | Code review | 100% code reviewed | Process |
| Q4 | CI passing | All checks pass | Automated |

---

### Process Criteria

| ID | Criterion | Target | Verification |
|----|-----------|--------|--------------|
| P1 | Duration | ≤ 12 weeks | Calendar |
| P2 | Scope | No scope additions | Manual |
| P3 | Change log | All changes logged | Manual |

---

## Verification Methods

### Automated

| Criterion | Tool | Command |
|-----------|------|---------|
| Contract coverage | Custom script | `check_contracts` |
| Telemetry coverage | Custom script | `check_telemetry` |
| Test coverage | cargo-tarpaulin | `cargo tarpaulin` |
| CI passing | CI | GitHub Actions |

### Manual

| Criterion | Method | Reviewer |
|-----------|--------|----------|
| View migration | Code review | Senior Engineer |
| Documentation | Doc review | Tech Writer |
| Code review | Process check | Technical Lead |

### Measurement

| Criterion | Tool | Method |
|-----------|------|--------|
| Parallel occupancy | Telemetry | Worker utilization |
| Performance | Benchmark | Frame time comparison |
| Stability | Stress test | 1-hour run |

---

## Pass/Fail Definition

### Pass

All criteria met:

- T1-T6: All pass
- Q1-Q4: All pass
- P1-P3: All pass

### Fail

Any criterion fails:

- Any T1-T6 fail
- Any Q1-Q4 fail
- Any P1-P3 fail

---

## Criterion Details

### T1: Contract Coverage

**Definition:** All hot systems have complete contracts.

**Complete contract:**
- phase defined
- reads defined
- writes defined
- parallel defined
- hot defined
- deterministic defined

**Measurement:**
```
hot_systems = get_hot_systems()
covered = hot_systems.where(has_complete_contract)
coverage = covered / hot_systems
```

**Pass:** coverage == 100%

---

### T2: View Migration

**Definition:** All hot systems use views, not &mut World.

**Measurement:**
```
hot_systems = get_hot_systems()
using_views = hot_systems.where(uses_view)
using_world = hot_systems.where(uses_mut_world)
```

**Pass:** using_world == 0

---

### T3: Parallel Occupancy

**Definition:** Workers utilized > 50% of time.

**Measurement:**
```
total_time = frame_duration
active_time = sum(worker_active_time)
occupancy = active_time / (total_time * worker_count)
```

**Pass:** occupancy > 0.5

---

### T4: Telemetry Coverage

**Definition:** All systems have timing data.

**Measurement:**
```
systems = get_all_systems()
timed = systems.where(has_timing_data)
coverage = timed / systems
```

**Pass:** coverage == 100%

---

### T5: Performance

**Definition:** No significant regression vs baseline.

**Measurement:**
```
baseline_frame_time = measure_baseline()
mvp_frame_time = measure_mvp()
regression = (mvp_frame_time - baseline_frame_time) / baseline_frame_time
```

**Pass:** regression ≤ 0.05 (5%)

---

### T6: Stability

**Definition:** No crashes in extended run.

**Measurement:**
```
run_duration = 1 hour
crash_count = run_stress_test(run_duration)
```

**Pass:** crash_count == 0

---

### Q1: Test Coverage

**Definition:** Code coverage > 80%.

**Measurement:**
```
coverage = line_coverage(ecr_modules)
```

**Pass:** coverage > 0.8

---

### Q2: Documentation

**Definition:** All required docs complete.

**Required docs:**
- ECR_01: System Contract DSL
- ECR_02: World Access Views
- ECR_04: Parallel Schedule Builder
- ECR_08: Engine Telemetry Spine

**Pass:** All docs have required sections complete.

---

### Q3: Code Review

**Definition:** All code reviewed.

**Measurement:**
```
commits = get_mvp_commits()
reviewed = commits.where(has_review_approval)
```

**Pass:** reviewed == commits

---

### Q4: CI Passing

**Definition:** All CI checks pass.

**Measurement:**
```
checks = get_ci_checks()
passing = checks.where(status == pass)
```

**Pass:** passing == checks

---

### P1: Duration

**Definition:** Completed within 12 weeks.

**Measurement:**
```
start_date = mvp_start
end_date = mvp_end
duration = end_date - start_date
```

**Pass:** duration ≤ 12 weeks

---

### P2: Scope

**Definition:** No scope additions.

**Measurement:**
```
initial_scope = get_initial_scope()
final_scope = get_final_scope()
additions = final_scope - initial_scope
```

**Pass:** additions == 0

---

### P3: Change Log

**Definition:** All changes logged.

**Measurement:**
```
changes = get_all_changes()
logged = changes.where(has_change_log_entry)
```

**Pass:** logged == changes

---

## Reporting

### Success Report

```
FIRST SLICE SUCCESS REPORT
===========================

Date: [date]
Duration: [weeks] weeks

Technical Criteria:
  T1 Contract Coverage: [PASS/FAIL] ([value]%)
  T2 View Migration: [PASS/FAIL] ([value] systems)
  T3 Parallel Occupancy: [PASS/FAIL] ([value]%)
  T4 Telemetry Coverage: [PASS/FAIL] ([value]%)
  T5 Performance: [PASS/FAIL] ([value]% regression)
  T6 Stability: [PASS/FAIL] ([value] crashes)

Quality Criteria:
  Q1 Test Coverage: [PASS/FAIL] ([value]%)
  Q2 Documentation: [PASS/FAIL]
  Q3 Code Review: [PASS/FAIL]
  Q4 CI Passing: [PASS/FAIL]

Process Criteria:
  P1 Duration: [PASS/FAIL] ([value] weeks)
  P2 Scope: [PASS/FAIL] ([value] additions)
  P3 Change Log: [PASS/FAIL]

OVERALL: [PASS/FAIL]
```

---

## Document Status

| Section | Completion |
|---------|------------|
| Success Criteria | 100% |
| Verification Methods | 100% |
| Pass/Fail Definition | 100% |
| Criterion Details | 100% |
| Reporting | 100% |

**Overall: 100%** — Success Criteria canonical
