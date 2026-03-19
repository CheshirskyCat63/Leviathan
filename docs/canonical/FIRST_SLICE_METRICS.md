# FIRST_SLICE_METRICS

**Document Type:** Governance Specification
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Technical Leads, QA

---

## Purpose

Define what to measure during first vertical slice. Enable data-driven decisions.

---

## Canonical Reference

This document aligns with:
- [FIRST_SLICE_SUCCESS_CRITERIA.md](FIRST_SLICE_SUCCESS_CRITERIA.md)
- [ECR_08_ENGINE_TELEMETRY_SPINE.md](../ecr/ECR_08_ENGINE_TELEMETRY_SPINE.md)

---

## Metric Categories

### Category 1: Technical Metrics

Measure implementation quality.

### Category 2: Quality Metrics

Measure code and doc quality.

### Category 3: Process Metrics

Measure process adherence.

---

## Technical Metrics

### TM-01: Contract Coverage

**Definition:** % of hot systems with complete contracts.

**Formula:** `covered_systems / total_hot_systems * 100`

**Target:** 100%

**Collection:** Automated script

**Frequency:** Daily

---

### TM-02: View Migration

**Definition:** % of hot systems using views.

**Formula:** `systems_with_views / total_hot_systems * 100`

**Target:** 100%

**Collection:** Code analysis

**Frequency:** Per PR

---

### TM-03: Parallel Occupancy

**Definition:** % of time workers are active.

**Formula:** `active_time / (total_time * worker_count) * 100`

**Target:** > 50%

**Collection:** Telemetry

**Frequency:** Per frame

---

### TM-04: Telemetry Coverage

**Definition:** % of systems with timing data.

**Formula:** `timed_systems / total_systems * 100`

**Target:** 100%

**Collection:** Automated script

**Frequency:** Daily

---

### TM-05: Frame Time

**Definition:** Average frame duration.

**Formula:** `sum(frame_times) / frame_count`

**Target:** No > 5% regression vs baseline

**Collection:** Telemetry

**Frequency:** Per frame

---

### TM-06: Crash Count

**Definition:** Number of crashes during test.

**Formula:** `count(crashes)`

**Target:** 0

**Collection:** Test harness

**Frequency:** Per test run

---

## Quality Metrics

### QM-01: Test Coverage

**Definition:** % of lines covered by tests.

**Formula:** `covered_lines / total_lines * 100`

**Target:** > 80%

**Collection:** cargo-tarpaulin

**Frequency:** Per commit

---

### QM-02: Documentation Coverage

**Definition:** % of required docs complete.

**Formula:** `complete_docs / required_docs * 100`

**Target:** 100%

**Collection:** Manual review

**Frequency:** Per phase

---

### QM-03: Code Review Coverage

**Definition:** % of commits reviewed.

**Formula:** `reviewed_commits / total_commits * 100`

**Target:** 100%

**Collection:** Git history

**Frequency:** Weekly

---

### QM-04: CI Pass Rate

**Definition:** % of CI runs passing.

**Formula:** `passing_runs / total_runs * 100`

**Target:** 100%

**Collection:** CI system

**Frequency:** Per commit

---

## Process Metrics

### PM-01: Duration

**Definition:** Weeks elapsed since MVP start.

**Formula:** `current_date - start_date`

**Target:** ≤ 12 weeks

**Collection:** Calendar

**Frequency:** Weekly

---

### PM-02: Scope Additions

**Definition:** Count of features added beyond locked scope.

**Formula:** `count(scope_additions)`

**Target:** 0

**Collection:** Scope audit

**Frequency:** Weekly

---

### PM-03: Change Log Compliance

**Definition:** % of changes with change log entry.

**Formula:** `logged_changes / total_changes * 100`

**Target:** 100%

**Collection:** Git history + change log

**Frequency:** Per PR

---

### PM-04: PR Velocity

**Definition:** Average time to merge PR.

**Formula:** `sum(merge_time - open_time) / pr_count`

**Target:** < 2 days

**Collection:** Git history

**Frequency:** Weekly

---

## Metric Dashboard

### Daily Metrics

| Metric | Collection | Display |
|--------|------------|---------|
| TM-01 Contract coverage | Automated | Gauge |
| TM-04 Telemetry coverage | Automated | Gauge |
| QM-01 Test coverage | Automated | Gauge |
| QM-04 CI pass rate | Automated | Gauge |

### Weekly Metrics

| Metric | Collection | Display |
|--------|------------|---------|
| TM-02 View migration | Code analysis | Gauge |
| TM-03 Parallel occupancy | Telemetry | Time series |
| TM-05 Frame time | Telemetry | Time series |
| QM-02 Doc coverage | Manual | Gauge |
| QM-03 Review coverage | Git | Gauge |
| PM-01 Duration | Calendar | Countdown |
| PM-02 Scope additions | Audit | Counter |
| PM-04 PR velocity | Git | Average |

### Per-Run Metrics

| Metric | Collection | Display |
|--------|------------|---------|
| TM-06 Crash count | Test | Counter |
| QM-01 Test coverage | Test | Gauge |

---

## Metric Thresholds

### Green (On Track)

| Metric | Threshold |
|--------|-----------|
| TM-01 Contract coverage | 100% |
| TM-02 View migration | 100% |
| TM-03 Parallel occupancy | > 50% |
| TM-04 Telemetry coverage | 100% |
| TM-05 Frame time | ≤ baseline * 1.05 |
| TM-06 Crash count | 0 |
| QM-01 Test coverage | > 80% |
| QM-04 CI pass rate | 100% |
| PM-01 Duration | ≤ 12 weeks |
| PM-02 Scope additions | 0 |

### Yellow (Warning)

| Metric | Threshold |
|--------|-----------|
| TM-03 Parallel occupancy | 30-50% |
| TM-05 Frame time | baseline * 1.05 - 1.10 |
| QM-01 Test coverage | 70-80% |
| PM-01 Duration | 10-12 weeks |

### Red (Critical)

| Metric | Threshold |
|--------|-----------|
| TM-03 Parallel occupancy | < 30% |
| TM-05 Frame time | > baseline * 1.10 |
| TM-06 Crash count | > 0 |
| QM-01 Test coverage | < 70% |
| PM-01 Duration | > 12 weeks |
| PM-02 Scope additions | > 0 |

---

## Metric Collection

### Automated Collection

| Metric | Tool | Config |
|--------|------|--------|
| TM-01 | Custom script | `scripts/check_contracts.sh` |
| TM-04 | Custom script | `scripts/check_telemetry.sh` |
| TM-05 | Telemetry | Built-in |
| TM-06 | Test harness | Built-in |
| QM-01 | cargo-tarpaulin | `.tarpaulin.toml` |
| QM-04 | CI | GitHub Actions |

### Manual Collection

| Metric | Method | Owner |
|--------|--------|-------|
| TM-02 | Code analysis | Engineer |
| QM-02 | Doc review | Tech Writer |
| QM-03 | Git audit | Technical Lead |
| PM-02 | Scope audit | Technical Lead |

---

## Metric Reporting

### Weekly Report

```
FIRST SLICE METRICS - WEEK [N]
==============================

Duration: [weeks]/12 weeks

Technical Metrics:
  TM-01 Contract Coverage: [value]% [GREEN/YELLOW/RED]
  TM-02 View Migration: [value]% [GREEN/YELLOW/RED]
  TM-03 Parallel Occupancy: [value]% [GREEN/YELLOW/RED]
  TM-04 Telemetry Coverage: [value]% [GREEN/YELLOW/RED]
  TM-05 Frame Time: [value]ms [GREEN/YELLOW/RED]
  TM-06 Crash Count: [value] [GREEN/YELLOW/RED]

Quality Metrics:
  QM-01 Test Coverage: [value]% [GREEN/YELLOW/RED]
  QM-02 Doc Coverage: [value]% [GREEN/YELLOW/RED]
  QM-03 Review Coverage: [value]% [GREEN/YELLOW/RED]
  QM-04 CI Pass Rate: [value]% [GREEN/YELLOW/RED]

Process Metrics:
  PM-01 Duration: [value] weeks [GREEN/YELLOW/RED]
  PM-02 Scope Additions: [value] [GREEN/YELLOW/RED]
  PM-03 Change Log: [value]% [GREEN/YELLOW/RED]
  PM-04 PR Velocity: [value] days [GREEN/YELLOW/RED]

Status: [ON TRACK / WARNING / CRITICAL]
```

---

## Document Status

| Section | Completion |
|---------|------------|
| Metric Categories | 100% |
| Technical Metrics | 100% |
| Quality Metrics | 100% |
| Process Metrics | 100% |
| Thresholds | 100% |
| Collection | 100% |
| Reporting | 100% |

**Overall: 100%** — Metrics canonical
