# ECR_FIRST_SLICE_ACCEPTANCE_GATE

**Document Type:** Implementation Planning
**Status:** Canonical
**Version:** 1.0.0
**Classification:** Internal / Critical
**Audience:** Implementation Team, Technical Lead

---

## Purpose

Define pass/fail gate for first vertical slice. Block next phase until gate passes.

---

## Canonical Reference

This document aligns with:
- [FIRST_SLICE_SUCCESS_CRITERIA.md](../canonical/FIRST_SLICE_SUCCESS_CRITERIA.md)
- [FIRST_SLICE_FAILURE_MODES.md](../canonical/FIRST_SLICE_FAILURE_MODES.md)
- [ECR_FIRST_SLICE_IMPLEMENTATION_PLAN.md](ECR_FIRST_SLICE_IMPLEMENTATION_PLAN.md)

---

## Gate Definition

**Pass:** All criteria met → Proceed to next phase.

**Fail:** Any criterion fails → Fix before proceeding.

**Block:** No new features until gate passes.

---

## Pass Criteria

### P1: Contract Completeness

| Criterion | Target | Verification |
|-----------|--------|--------------|
| All hot systems have contracts | 100% | Automated check |
| Contracts have all required fields | 100% | Compile-time |
| Contracts registered | 100% | Registry dump |

**Required fields:** name, phase, reads, writes, parallel, hot

**Pass if:** All systems have complete contracts.

---

### P2: View Migration

| Criterion | Target | Verification |
|-----------|--------|--------------|
| Systems use views | 100% | Code review |
| No &mut World in hot systems | 0 | Lint check |
| Views match contracts | 100% | Type check |

**Pass if:** No direct world access in migrated systems.

---

### P3: Schedule Correctness

| Criterion | Target | Verification |
|-----------|--------|--------------|
| Schedule builds | Yes | No panic |
| Batches identified | ≥ 1 | Schedule dump |
| Conflicts detected | Correct | Manual review |
| No deadlocks | 0 | Stress test |

**Pass if:** Schedule executes without hang or crash.

---

### P4: Telemetry Coverage

| Criterion | Target | Verification |
|-----------|--------|--------------|
| All systems timed | 100% | Telemetry dump |
| Timing data valid | Yes | Sanity check |
| Dump produces output | Yes | File exists |

**Pass if:** All systems have timing data.

---

### P5: Performance

| Criterion | Target | Verification |
|-----------|--------|--------------|
| Frame time regression | ≤ 5% | Benchmark |
| System time regression | ≤ 5% | Benchmark |
| No new overhead spikes | Yes | Profiler |

**Pass if:** No significant performance regression.

---

### P6: Correctness

| Criterion | Target | Verification |
|-----------|--------|--------------|
| Output matches baseline | 100% | Comparison |
| Entity state correct | Yes | Test |
| No behavior changes | Yes | Test |

**Pass if:** Behavior identical to baseline.

---

### P7: Stability

| Criterion | Target | Verification |
|-----------|--------|--------------|
| No crashes | 0 | Stress test |
| No panics | 0 | Stress test |
| No memory leaks | 0 | Profiler |

**Pass if:** Stable for 1-hour stress test.

---

## Fail Criteria

### F1: Contract Incomplete

**Fail if:**
- Missing contract for hot system
- Missing required field
- Contract not registered

**Action:** Fix contract, do not proceed.

---

### F2: View Bypass

**Fail if:**
- System uses &mut World
- View does not match contract
- Access outside declared scope

**Action:** Fix view, do not proceed.

---

### F3: Schedule Broken

**Fail if:**
- Schedule does not build
- Deadlock during execution
- Wrong execution order

**Action:** Fix scheduler, do not proceed.

---

### F4: Telemetry Missing

**Fail if:**
- System not timed
- Timing data invalid
- No telemetry output

**Action:** Fix telemetry, do not proceed.

---

### F5: Performance Regression

**Fail if:**
- Frame time > 5% regression
- System time > 5% regression
- Unexpected overhead

**Action:** Investigate and fix, do not proceed.

---

### F6: Correctness Failure

**Fail if:**
- Output differs from baseline
- Entity state incorrect
- Behavior changed

**Action:** Fix correctness, do not proceed.

---

### F7: Stability Failure

**Fail if:**
- Crash during test
- Panic during test
- Memory leak detected

**Action:** Fix stability, do not proceed.

---

## Verification Commands

### Contract Check

```bash
cargo test -p engene_runtime_contract --test contract_completeness
```

**Expected:** All tests pass.

---

### View Check

```bash
cargo clippy -p engene_world -- -D world-access
```

**Expected:** No warnings.

---

### Schedule Check

```bash
cargo test -p engene_scheduler --test schedule_correctness
```

**Expected:** All tests pass.

---

### Telemetry Check

```bash
cargo run -- --dump-telemetry
```

**Expected:** Output file with all systems timed.

---

### Performance Check

```bash
cargo bench --bench first_slice
```

**Expected:** No > 5% regression.

---

### Correctness Check

```bash
cargo test --test correctness --release
```

**Expected:** All tests pass.

---

### Stability Check

```bash
cargo run --release -- --stress-test 3600
```

**Expected:** 0 crashes, 0 panics.

---

## Gate Execution

### Step 1: Run All Checks

```bash
./scripts/run_acceptance_gate.sh
```

### Step 2: Review Output

```
ACCEPTANCE GATE RESULTS
=======================

P1 Contract Completeness: PASS
P2 View Migration: PASS
P3 Schedule Correctness: PASS
P4 Telemetry Coverage: PASS
P5 Performance: PASS
P6 Correctness: PASS
P7 Stability: PASS

OVERALL: PASS
```

### Step 3: Document Results

Save output to `acceptance_gate_results.txt`.

### Step 4: Technical Lead Sign-off

Required for gate pass.

---

## Forbidden Before Gate Pass

### No New Features

| Forbidden | Reason |
|-----------|--------|
| Add new subsystem | Gate not passed |
| Add new system | Gate not passed |
| Add new contract field | Gate not passed |
| Add new view type | Gate not passed |

---

### No Scope Expansion

| Forbidden | Reason |
|-----------|--------|
| Add ECR_03 | Not in MVP |
| Add ECR_05 | Not in MVP |
| Add ECR_06 | Not in MVP |
| Add ECR_07 | Not in MVP |
| Add ECR_09 | Not in MVP |
| Add ECR_10 | Not in MVP |

---

### No Architecture Changes

| Forbidden | Reason |
|-----------|--------|
| Change Phase enum | Frozen |
| Change SystemDescriptor fields | Frozen |
| Change ScheduleBatch structure | Frozen |
| Change telemetry format | Frozen |

---

## Gate Sign-off

### Required Approvals

| Role | Required |
|------|----------|
| Implementation Lead | Yes |
| Technical Lead | Yes |
| QA | Yes |

---

### Sign-off Template

```
FIRST SLICE ACCEPTANCE GATE SIGN-OFF
====================================

Date: [date]
Implementation Lead: [name] [signature]
Technical Lead: [name] [signature]
QA: [name] [signature]

All criteria passed: YES
Ready for next phase: YES

Notes:
[any notes]
```

---

## Next Phase Entry

### Can Proceed If

- All P1-P7: PASS
- No F1-F7: FAIL
- Sign-off complete

### Next Phase

After gate passes:
- Wave 2 planning
- Additional subsystems
- Broader migration

---

## Document Status

| Section | Completion |
|---------|------------|
| Pass Criteria | 100% |
| Fail Criteria | 100% |
| Verification Commands | 100% |
| Forbidden Actions | 100% |
| Sign-off Process | 100% |

**Overall: 100%** — Acceptance Gate canonical
