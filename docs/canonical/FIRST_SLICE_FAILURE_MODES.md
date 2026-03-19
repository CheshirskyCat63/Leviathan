# FIRST_SLICE_FAILURE_MODES

**Document Type:** Governance Specification
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Technical Leads, QA

---

## Purpose

Define how first vertical slice can fail. Enable early detection and prevention.

---

## Canonical Reference

This document aligns with:
- [FIRST_VERTICAL_SLICE_LOCK.md](FIRST_VERTICAL_SLICE_LOCK.md)
- [FIRST_SLICE_SUCCESS_CRITERIA.md](FIRST_SLICE_SUCCESS_CRITERIA.md)

---

## Failure Categories

### Category 1: Technical Failure

Implementation does not work.

### Category 2: Quality Failure

Implementation works but quality insufficient.

### Category 3: Process Failure

Process violated, scope creeped.

---

## Technical Failures

### TF-01: Contract Not Enforced

**Description:** Systems bypass contract requirements.

**Symptom:** System accesses undeclared components.

**Detection:** Runtime error or audit.

**Prevention:**
- Compile-time validation
- Runtime assertions in debug
- Code review

**Recovery:** Fix system, add missing contract.

---

### TF-02: View Bypass

**Description:** System accesses world directly.

**Symptom:** `&mut World` in hot system.

**Detection:** Code review, lint.

**Prevention:**
- Lint rule banning &mut World in hot systems
- Code review checklist

**Recovery:** Migrate system to use view.

---

### TF-03: Scheduler Deadlock

**Description:** Parallel scheduler hangs.

**Symptom:** Frame never completes.

**Detection:** Timeout, watchdog.

**Prevention:**
- Formal dependency graph validation
- Deadlock detection in debug
- Stress testing

**Recovery:** Fix dependency cycle, add barrier.

---

### TF-04: Data Race

**Description:** Parallel systems access same data incorrectly.

**Symptom:** Inconsistent state, crash.

**Detection:** Race detector, crash.

**Prevention:**
- Conflict detection in scheduler
- Borrow enforcement in views
- Testing with sanitizers

**Recovery:** Add conflict edge, make sequential.

---

### TF-05: Performance Regression

**Description:** MVP slower than baseline.

**Symptom:** Frame time > 5% regression.

**Detection:** Benchmark.

**Prevention:**
- Continuous benchmarking
- Performance gates in CI

**Recovery:** Profile, optimize, or accept regression.

---

### TF-06: Crash

**Description:** Implementation crashes.

**Symptom:** Panic, segfault.

**Detection:** Crash during test.

**Prevention:**
- Extensive testing
- Fuzzing
- Code review

**Recovery:** Fix bug, add test.

---

## Quality Failures

### QF-01: Test Coverage Insufficient

**Description:** Code coverage < 80%.

**Symptom:** Coverage report shows gaps.

**Detection:** Coverage tool.

**Prevention:**
- Write tests with code
- Coverage gates in CI

**Recovery:** Write missing tests.

---

### QF-02: Documentation Incomplete

**Description:** Required sections missing.

**Symptom:** Doc review finds gaps.

**Detection:** Manual review.

**Prevention:**
- Use doc template
- Doc review checklist

**Recovery:** Complete documentation.

---

### QF-03: Code Not Reviewed

**Description:** Code merged without review.

**Symptom:** No review approval on commit.

**Detection:** Process audit.

**Prevention:**
- Branch protection rules
- Required reviewers in CI

**Recovery:** Conduct review, fix issues.

---

### QF-04: CI Not Passing

**Description:** CI checks failing.

**Symptom:** Red CI status.

**Detection:** CI dashboard.

**Prevention:**
- Fix failures immediately
- Don't merge failing PRs

**Recovery:** Fix failing tests/lints.

---

## Process Failures

### PF-01: Scope Creep

**Description:** Features added beyond locked scope.

**Symptom:** New features not in FIRST_VERTICAL_SLICE_LOCK.

**Detection:** Scope audit.

**Prevention:**
- Scope lock document
- Change control process
- Regular scope review

**Recovery:** Remove feature or get approval.

---

### PF-02: Duration Overrun

**Description:** MVP takes > 12 weeks.

**Symptom:** Not complete after 12 weeks.

**Detection:** Weekly tracking.

**Prevention:**
- Realistic estimates
- Weekly progress tracking
- Early escalation

**Recovery:** Extend with approval or cut scope.

---

### PF-03: Subsystem Added

**Description:** New subsystem added to MVP.

**Symptom:** Work on ECR_03, 05, 06, 07, 09, or 10.

**Detection:** Code review, commit history.

**Prevention:**
- Clear locked scope
- Code review checklist

**Recovery:** Stop work, defer subsystem.

---

### PF-04: Change Log Missing

**Description:** Changes not logged.

**Symptom:** Change log not updated.

**Detection:** Doc review.

**Prevention:**
- Change log in PR template
- CI check for change log

**Recovery:** Update change log.

---

## Failure Detection

### Continuous Detection

| Failure | Detection | Frequency |
|---------|-----------|-----------|
| TF-03 Deadlock | Watchdog | Every frame |
| TF-05 Performance | Benchmark | Every commit |
| TF-06 Crash | Test run | Every commit |
| QF-01 Coverage | Coverage tool | Every commit |
| QF-04 CI | CI | Every commit |

### Periodic Detection

| Failure | Detection | Frequency |
|---------|-----------|-----------|
| TF-01 Contract | Audit | Weekly |
| TF-02 View bypass | Code review | Per PR |
| TF-04 Data race | Sanitizer | Weekly |
| QF-02 Documentation | Review | Per phase |
| QF-03 Code review | Process audit | Weekly |
| PF-01 Scope creep | Scope audit | Weekly |
| PF-02 Duration | Progress tracking | Weekly |

---

## Failure Severity

### Critical (Block MVP)

| Failure | Severity |
|---------|----------|
| TF-03 Deadlock | Critical |
| TF-04 Data race | Critical |
| TF-06 Crash | Critical |

**Action:** Stop, fix immediately.

---

### Major (Block Release)

| Failure | Severity |
|---------|----------|
| TF-01 Contract not enforced | Major |
| TF-02 View bypass | Major |
| TF-05 Performance regression | Major |

**Action:** Fix before declaring success.

---

### Minor (Block Quality Gate)

| Failure | Severity |
|---------|----------|
| QF-01 Test coverage | Minor |
| QF-02 Documentation | Minor |
| QF-03 Code review | Minor |
| QF-04 CI | Minor |

**Action:** Fix before release.

---

### Process Violation

| Failure | Severity |
|---------|----------|
| PF-01 Scope creep | Process |
| PF-02 Duration overrun | Process |
| PF-03 Subsystem added | Process |
| PF-04 Change log missing | Process |

**Action:** Escalate to Technical Lead.

---

## Failure Response

### Response Process

1. **Detect:** Identify failure
2. **Classify:** Determine severity
3. **Communicate:** Notify team
4. **Fix:** Implement fix
5. **Verify:** Confirm fix works
6. **Document:** Update change log
7. **Prevent:** Add prevention measure

---

## Failure Prevention

### Prevention by Category

| Category | Prevention |
|----------|------------|
| Technical | Testing, validation, code review |
| Quality | CI gates, coverage requirements |
| Process | Scope lock, change control |

---

## Document Status

| Section | Completion |
|---------|------------|
| Failure Categories | 100% |
| Technical Failures | 100% |
| Quality Failures | 100% |
| Process Failures | 100% |
| Detection | 100% |
| Severity | 100% |
| Response | 100% |

**Overall: 100%** — Failure Modes canonical
